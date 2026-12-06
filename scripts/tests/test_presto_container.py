"""Lifecycle regressions; simulated Docker is not real T2 evidence."""
import contextlib
import io
import importlib.util
from pathlib import Path
import subprocess
import unittest

SPEC = importlib.util.spec_from_file_location(
    'container_runner', Path(__file__).parents[1] / 'engines/presto-container.py')
runner = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(runner)


CASES = [{'name': 'day'}]
SESSION = {'offset_clause_enabled': 'true'}


class LifecycleTests(unittest.TestCase):
    def exercise(self, fail=None, verify_failure=False, version='"0.296-8661b73"'):
        calls, endpoints = [], []

        def command(*args, **kwargs):
            calls.append((args, kwargs))
            if args[0] == fail:
                raise subprocess.CalledProcessError(1, ['docker'])
            if args[0] == 'inspect':
                return '{"8080/tcp":[{"HostPort":"12345"}]}'
            if args[:1] == ('exec',) and 'SELECT DISTINCT node_version FROM system.runtime.nodes' in args:
                return version
            return ''

        def verify(endpoint, cases, session):
            endpoints.append((endpoint, cases, session))
            if verify_failure:
                raise ValueError('mismatch')

        if fail or verify_failure or version != '"0.296-8661b73"':
            with self.assertRaises((subprocess.SubprocessError, ValueError, TimeoutError)):
                runner.run(CASES, SESSION, command, verify, lambda _: None)
        else:
            runner.run(CASES, SESSION, command, verify, lambda _: None)
        return calls, endpoints

    def test_success_executes_the_manifest_and_removes_owned_container(self):
        calls, endpoints = self.exercise()
        self.assertEqual(endpoints, [('http://127.0.0.1:12345', CASES, SESSION)])
        self.assertEqual(calls[0][0][0], 'info')
        self.assertIn(runner.IMAGE, calls[1][0])
        create = next(args for args, _ in calls if args[0] == 'create')
        self.assertIn('127.0.0.1::8080', create)
        name = create[create.index('--name') + 1]
        self.assertEqual(calls[-1][0], ('rm', '--force', name))
        # Fixtures travel in the manifest over HTTP; the runner pipes no SQL file into the engine.
        self.assertFalse(any('input' in kwargs for _, kwargs in calls))
        self.assertFalse((runner.ROOT / 'scripts/engines/presto-fixture.sql').exists())

    def test_failures_after_creation_always_remove_container(self):
        for stage in ['create', 'cp', 'start', 'inspect']:
            with self.subTest(stage=stage):
                calls, endpoints = self.exercise(fail=stage)
                self.assertEqual(calls[-1][0][0], 'rm')
                self.assertEqual(endpoints, [])
        calls, _ = self.exercise(verify_failure=True)
        self.assertEqual(calls[-1][0][0], 'rm')

    def test_unexpected_version_fails_before_execution_and_cleans_up(self):
        calls, endpoints = self.exercise(version='"0.294-other"')
        self.assertEqual(calls[-1][0][0], 'rm')
        self.assertEqual(endpoints, [])

    def test_memory_worker_readiness_precedes_execution_and_retries_only_no_nodes(self):
        calls = []

        def command(*args, **kwargs):
            calls.append(args)
            if args[0] == 'inspect':
                return '{"8080/tcp":[{"HostPort":"12345"}]}'
            if 'SELECT DISTINCT node_version FROM system.runtime.nodes' in args:
                return '"0.296-8661b73"'
            if any('cube_readiness_0 AS SELECT' in arg for arg in args):
                raise subprocess.CalledProcessError(1, 'docker', stderr='No nodes available')
            return ''

        runner.run(CASES, SESSION, command, lambda *_: calls.append(('verify',)), lambda _: None)
        probes = [args for args in calls if any(' AS SELECT 1' in arg for arg in args)]
        self.assertEqual(len(probes), 2)
        self.assertLess(calls.index(probes[-1]), calls.index(('verify',)))
        self.assertEqual(calls[-1][0], 'rm')

    def test_failure_diagnostics_are_fixed_and_preserve_cleanup(self):
        output = io.StringIO()
        with contextlib.redirect_stderr(output):
            calls, _ = self.exercise(verify_failure=True)
        self.assertIn('engine failure stage: manifest-execution', output.getvalue())
        self.assertEqual(calls[-1][0][0], 'rm')
        safe = 'nextUri must remain on the configured origin'
        self.assertEqual(runner.SMOKE.failure_category(ValueError(safe)), safe)
        self.assertEqual(runner.SMOKE.failure_category(ValueError('private endpoint')), 'ValueError')

    def test_create_timeout_attempts_cleanup(self):
        calls = []

        def command(*args, **kwargs):
            calls.append(args)
            if args[0] == 'create':
                raise subprocess.TimeoutExpired('docker', 60)
            return ''

        with self.assertRaises(subprocess.TimeoutExpired):
            runner.run(CASES, SESSION, command)
        self.assertEqual(calls[-1][0], 'rm')

    def test_pre_creation_failure_does_not_remove_unowned_container(self):
        for stage in ['info', 'pull']:
            calls, _ = self.exercise(fail=stage)
            self.assertNotIn('rm', [args[0] for args, _ in calls])


class EngineTestsTests(unittest.TestCase):
    """The engine tests of the crates above the kernel, as both container tiers run them."""
    manifest = runner.SMOKE.MANIFEST
    CASES = [{'name': 'other', 'fixture': ['CREATE other']},
             {'name': manifest.ENGINE_TEST_FIXTURE, 'fixture': ['DROP t', 'CREATE t']}]

    def outcome(self, outputs, cases=None, codes=None):
        loaded, runs, reported = [], [], []

        def run(argv, **kwargs):
            runs.append((argv, kwargs))
            index = len(runs) - 1
            return subprocess.CompletedProcess(argv, (codes or [0, 0])[index], stdout=outputs[index])

        count = self.manifest.engine_tests('presto', 'http://127.0.0.1:1', cases or self.CASES,
                                           loaded.append, run, reported.append)
        return count, loaded, runs, reported

    def test_the_fixture_is_loaded_and_each_crate_is_tested_on_the_named_engine(self):
        ok = 'running 2 tests\ntest presto_runs ... ok\ntest druid_runs ... ignored\n'
        count, loaded, runs, reported = self.outcome(
            [ok, 'test a::on_presto ... ok\ntest b ... ok\n', 'test metrics_on_presto ... ok\n',
             'test the_service_computes_on_presto ... ok\n'], codes=[0, 0, 0, 0])
        self.assertEqual((count, loaded, reported), (5, ['DROP t', 'CREATE t'], []))
        self.assertEqual(len(runs), 4)
        self.assertEqual([argv[argv.index('-p') + 1] for argv, _ in runs], list(self.manifest.ENGINE_TESTS))
        for argv, kwargs in runs:
            self.assertEqual(argv[-4:], ('engines', '--', '--ignored', 'presto'))
            self.assertIn('--locked', argv)
            self.assertEqual(kwargs['env']['PPCUBE_PRESTO_URL'], 'http://127.0.0.1:1')
            # What a test prints is kept out of the evidence.
            self.assertEqual(kwargs['stderr'], subprocess.DEVNULL)

    def test_a_failure_names_the_test_and_nothing_it_printed(self):
        output = "test presto_runs ... FAILED\nthread panicked: secret value 42\n"
        with self.assertRaisesRegex(ValueError, '^engine tests failed$'):
            self.outcome([output], codes=[101])
        reported = []
        run = lambda argv, **kwargs: subprocess.CompletedProcess(argv, 101, stdout=output)
        with self.assertRaises(ValueError):
            self.manifest.engine_tests('presto', 'http://127.0.0.1:1', self.CASES, lambda _: None, run,
                                       reported.append)
        self.assertEqual(reported, ['engine test failed: pp-semantic-execute presto_runs'])
        # A build that fails has no test lines and is a failure all the same.
        with self.assertRaisesRegex(ValueError, '^engine tests failed$'):
            self.outcome([''], codes=[101])

    def test_no_test_and_no_fixture_are_not_a_pass(self):
        with self.assertRaisesRegex(ValueError, '^engine tests did not run$'):
            self.outcome(['running 0 tests\n'])
        with self.assertRaisesRegex(ValueError, '^engine tests need their fixture$'):
            self.outcome([], cases=[{'name': 'other', 'fixture': ['CREATE other']}])
        for message in self.manifest.ENGINE_TEST_FAILURES:
            self.assertEqual(runner.SMOKE.failure_category(ValueError(message)), message)

    def test_the_presto_tier_runs_them_after_the_manifest_and_states_the_count(self):
        order = []
        runner.suite('http://127.0.0.1:1', self.CASES, SESSION,
                     lambda *arguments: order.append('manifest'),
                     lambda engine, endpoint, cases, load: order.append(engine) or 2)
        self.assertEqual(order, ['manifest', 'presto'])
        self.assertEqual(runner.PASSED['engine_tests'], 2)
        self.assertEqual(self.manifest.engine_tests_evidence(2),
                         '; 2 engine tests of pp-semantic-execute, pp-semantic-check, pp-semantic-compute, '
                         'pp-semantic-service (P1-RUN-006, P1-CHK-006, P2-COMP-005, P2-SVC-007)')
        # A manifest that fails stops the run before any test.
        def failing(*arguments):
            raise ValueError('result differs from the case expectation')
        with self.assertRaises(ValueError):
            runner.suite('http://127.0.0.1:1', self.CASES, SESSION, failing,
                         lambda *arguments: self.fail('tests ran'))


if __name__ == '__main__':
    unittest.main()
