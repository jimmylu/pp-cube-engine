"""Lifecycle, loading and comparison regressions; simulated Docker is not real evidence."""
import importlib.util
import io
from pathlib import Path
import subprocess
import unittest

SPEC = importlib.util.spec_from_file_location(
    'druid_runner', Path(__file__).parents[1] / 'engines/druid-container.py')
runner = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(runner)

SQL = 'SELECT sum(a) "sales__amount" FROM druid.sales_dtl WHERE c = ?'
SESSION = {'useApproximateCountDistinct': 'false'}
STATEMENT = ('REPLACE INTO "sales_dtl" OVERWRITE ALL SELECT "sale_id", TIME_PARSE("sold_at") AS "__time" '
             "FROM TABLE(EXTERN('{}', '{}', '[]')) PARTITIONED BY ALL")


def case(**changes):
    value = {'name': 'equals', 'scenario': 'B0-DRUID-004', 'fixture': [STATEMENT], 'sql': SQL,
             'params': [{'type': 'text', 'value': 'C1'}], 'columns': ['sales__amount'], 'rows': [[30]],
             'query': {'measures': ['sales.amount']}, 'timezone': 'UTC', 'security_filters': []}
    value.update(changes)
    return value


class LifecycleTests(unittest.TestCase):
    def exercise(self, fail=None, verify_failure=False, model='cubes: []'):
        calls, verified = [], []

        def command(*args, **kwargs):
            calls.append(args)
            if args[0] == fail:
                raise subprocess.CalledProcessError(1, ['docker'])
            if args[0] == 'inspect':
                return '{"8888/tcp":[{"HostPort":"12345"}]}'
            return ''

        def start_cube(command, directory, data_sources, database):
            command('create', '--name', 'cube-core-x')
            self.assertEqual(database['DB_TYPE'], 'druid')
            self.assertEqual((Path(directory) / 'model.yml').read_text(), model)
            return 'cube-core-x', 'http://127.0.0.1:4000'

        def verify(endpoint, cases, session, cube):
            verified.append((endpoint, session, cube))
            if verify_failure:
                raise ValueError('result differs from the case expectation')

        arguments = ([case()], SESSION, model, ['warehouse'], command, verify, lambda endpoint: None,
                     start_cube)
        if fail or verify_failure:
            with self.assertRaises((subprocess.SubprocessError, ValueError)):
                runner.run(*arguments)
        else:
            runner.run(*arguments)
        return calls, verified

    def test_success_verifies_on_the_loopback_port_and_removes_both_containers(self):
        calls, verified = self.exercise()
        self.assertEqual(verified, [('http://127.0.0.1:12345', SESSION, 'http://127.0.0.1:4000')])
        create = next(args for args in calls if args[0] == 'create')
        self.assertIn('127.0.0.1::8888', create)
        self.assertIn(runner.IMAGE, create)
        name = create[create.index('--name') + 1]
        self.assertEqual([args for args in calls if args[0] == 'rm'],
                         [('rm', '--force', 'cube-core-x'), ('rm', '--force', name)])

    def test_the_engine_runs_the_settings_the_cases_need(self):
        script = runner.script()
        self.assertIn('druid.generic.useDefaultValueForNull=false', script)
        self.assertEqual(script.count('druid.processing.numMergeBuffers=6'), 2)
        for service in runner.SERVICES:
            self.assertIn('bin/run-druid ' + service + ' ', script)
        # A background command followed by `;` is a shell syntax error.
        self.assertNotIn('&;', script.replace(' ', ''))
        self.assertTrue(script.endswith('\nwait'))

    def test_failures_after_creation_remove_what_was_created(self):
        for stage in ['start', 'inspect']:
            with self.subTest(stage=stage):
                calls, verified = self.exercise(fail=stage)
                self.assertEqual(calls[-1][0], 'rm')
                self.assertEqual(verified, [])
        calls, _ = self.exercise(verify_failure=True)
        self.assertEqual([args[0] for args in calls[-2:]], ['rm', 'rm'])

    def test_pre_creation_failure_removes_nothing(self):
        for stage in ['info', 'pull']:
            calls, _ = self.exercise(fail=stage)
            self.assertNotIn('rm', [args[0] for args in calls])

    def test_readiness_needs_every_service_a_fixture_uses_and_the_pinned_version(self):
        up = {
            'SELECT 1 AS probe': [{'probe': 1}],
            'SELECT COUNT(*) AS segments FROM sys.segments': [[0]],
            '/druid/coordinator/v1/isLeader': {'leader': True},
            '/druid/indexer/v1/isLeader': {'leader': True},
            '/druid/indexer/v1/workers': [{'worker': {}}],
            '/status': {'version': runner.VERSION},
        }

        def engine(answers, calls=None):
            def ask(endpoint, path, body=None, timeout=60):
                key = body['query'] if body else path
                if calls is not None:
                    calls.append(key)
                return answers[key]
            return ask

        calls = []
        runner.ready('http://x', engine(up, calls), lambda _: None)
        self.assertEqual(calls, list(up))

        # Each service is waited for: the broker, what the coordinator knows, the two
        # leaders and a worker to run a task. One of them late is not an error.
        refused = ValueError('Druid returned a query error')
        for key, late in [('SELECT 1 AS probe', [OSError('refused'), up['SELECT 1 AS probe']]),
                          ('SELECT COUNT(*) AS segments FROM sys.segments', [refused, [[0]]]),
                          ('/druid/coordinator/v1/isLeader', [refused, {'leader': True}]),
                          ('/druid/indexer/v1/isLeader', [refused, {'leader': True}])]:
            pauses = []
            answers = dict(up)
            waiting = list(late)
            answers[key] = None

            def ask(endpoint, path, body=None, timeout=60, key=key, waiting=waiting, answers=answers):
                asked = body['query'] if body else path
                if asked != key:
                    return answers[asked]
                answer = waiting.pop(0) if len(waiting) > 1 else waiting[0]
                if isinstance(answer, Exception):
                    raise answer
                return answer

            runner.ready('http://x', ask, pauses.append)
            self.assertEqual(pauses, [5], key)

        # A leader that is not one yet, and no worker yet, are waited for as well.
        for key, never in [('/druid/coordinator/v1/isLeader', {'leader': False}),
                           ('/druid/indexer/v1/isLeader', {'leader': False}),
                           ('/druid/indexer/v1/workers', []),
                           ('SELECT COUNT(*) AS segments FROM sys.segments', {'error': 'x'}),
                           ('SELECT 1 AS probe', [])]:
            with self.assertRaisesRegex(TimeoutError, 'Druid did not become ready', msg=key):
                runner.ready('http://x', engine({**up, key: never}), lambda _: None, attempts=2)

        with self.assertRaisesRegex(ValueError, 'unexpected engine version'):
            runner.ready('http://x', engine({**up, '/status': {'version': '27.0.0'}}), lambda _: None)

    def test_a_refusal_carries_its_status_and_nothing_of_the_answer(self):
        import urllib.error

        class Refusing:
            def open(self, request, timeout):
                raise urllib.error.HTTPError(request.full_url, 503, 'secret server text', {}, io.BytesIO(b'{"error":"x"}'))

        opener = runner.urllib.request.build_opener
        runner.urllib.request.build_opener = lambda *handlers: Refusing()
        try:
            runner.PROGRESS.clear()
            runner.PROGRESS.update(stage='fixture', case='day', statement=1)
            with self.assertRaises(ValueError) as raised:
                runner.call('http://127.0.0.1:1', '/druid/v2/sql/task', {'query': 'x'})
        finally:
            runner.urllib.request.build_opener = opener
        self.assertEqual(runner.failure(raised.exception),
                         'Druid returned a query error at stage=fixture case=day statement=1 http=503')
        # The status of an earlier refusal is not put on another kind of failure.
        self.assertEqual(runner.failure(ValueError('unexpected result size')),
                         'unexpected result size at stage=fixture case=day statement=1')
        runner.PROGRESS.clear()


class LoadTests(unittest.TestCase):
    def load(self, segment_answers, statuses=('RUNNING', 'SUCCESS'),
             columns=([], [['sale_id']], [['sale_id'], ['__time'], ['older']])):
        segment_answers, statuses, submitted = iter(segment_answers), iter(statuses), []
        columns = iter(columns)

        def ask(endpoint, path, body=None, timeout=60):
            if path == '/druid/v2/sql/task':
                submitted.append(body['query'])
                return {'taskId': 'query-1'}
            if path.startswith('/druid/indexer/'):
                return {'status': {'status': next(statuses)}}
            self.assertEqual(body['parameters'], [{'type': 'VARCHAR', 'value': 'sales_dtl'}])
            if 'INFORMATION_SCHEMA' in body['query']:
                return next(columns)
            return next(segment_answers)

        runner.load('http://x', STATEMENT, ask, lambda _: None, attempts=3)
        return submitted

    def test_loaded_means_a_new_version_is_served_and_no_older_one(self):
        old, new = ['v1', 1, 0], ['v2', 1, 0]
        # Before; then the old version is still served beside the new one; then only the new.
        self.assertEqual(self.load([[old], [old, new], [['v1', 1, 1], new]]), [STATEMENT])
        with self.assertRaisesRegex(TimeoutError, 'ingested segments were not served'):
            self.load([[old], [old], [old], [old]])

    def test_loaded_also_means_sql_knows_every_written_column(self):
        # The broker learns a datasource and its columns after the segment is served;
        # `sold_at` is read, not written, and is not waited for.
        with self.assertRaisesRegex(TimeoutError, 'ingested columns were not known to SQL'):
            self.load([[], [['v2', 1, 0]]], columns=([], [['sale_id']], [['sale_id']]))

    def test_a_failed_or_endless_task_and_a_foreign_statement_fail(self):
        with self.assertRaisesRegex(ValueError, 'ingestion task failed'):
            self.load([[]], statuses=('FAILED',))
        with self.assertRaisesRegex(TimeoutError, 'ingestion task did not finish'):
            self.load([[]], statuses=('RUNNING', 'RUNNING', 'RUNNING'))
        with self.assertRaisesRegex(ValueError, 'unsupported fixture statement'):
            runner.load('http://x', 'DROP TABLE sales_dtl', lambda *a: self.fail('submitted'))


class SuiteTests(unittest.TestCase):
    def suite(self, cases, answer=(SQL + '\nLIMIT 10000', ['C1']), result=(['sales__amount'], [[30]]),
              cube='http://cube'):
        loaded, executed = [], []

        def run(endpoint, sql, timeout, parameters, session):
            executed.append((sql, parameters, session))
            return result

        runner.suite('http://x', cases, SESSION, cube, run,
                     lambda endpoint, statement: loaded.append(statement), lambda cube, query: answer)
        return loaded, executed

    def test_fixtures_load_once_and_the_kernel_sql_runs_with_its_parameters_and_session(self):
        loaded, executed = self.suite([case(), case(name='again')])
        self.assertEqual(loaded, [STATEMENT])
        self.assertEqual(executed, [(SQL, ({'type': 'text', 'value': 'C1'},), SESSION)] * 2)

    def test_differences_fail_by_category_and_name_the_case(self):
        good = (SQL + '\nLIMIT 10000', ['C1'])
        for answer, result, message, stage in [
                ((SQL, ['C1']), None, 'Cube Core SQL differs from the kernel', 'cube-core-sql'),
                ((good[0], ['C2']), None, 'Cube Core parameters differ from the kernel', 'cube-core-sql'),
                (good, (['sales__amount'], [[31]]), 'result differs from the case expectation', 'execution'),
                (good, (['other'], [[30]]), 'result differs from the case expectation', 'execution')]:
            with self.subTest(message=message):
                with self.assertRaises(ValueError) as failure:
                    self.suite([case()], answer, result)
                self.assertEqual(runner.failure(failure.exception),
                                 message + ' at stage=' + stage + ' case=equals')

    def relation(self, relation, answer, cube_sql_runs=False):
        """One case stating `relation`; Cube answers `answer` (an HTTP status means it refuses)."""
        executed = []

        def ask(cube, query):
            if isinstance(answer, int):
                raise runner.urllib.error.HTTPError('http://cube', abs(answer), 'refused', {},
                                                  io.BytesIO(b'{"error": "x"}' if answer > 0 else b'<html>'))
            return answer

        def run(endpoint, sql, timeout, parameters, session):
            executed.append((sql, parameters))
            if sql != SQL and not cube_sql_runs:
                raise ValueError('Druid returned a query error')
            return ['sales__amount'], [[30]]

        runner.suite('http://x', [case(cube_core=relation)], SESSION, 'http://cube', run,
                     lambda endpoint, statement: None, ask)
        return executed

    def test_a_case_cube_core_refuses_needs_its_refusal(self):
        # The kernel's SQL still runs and must return the expected rows.
        for status in (400, 500):
            self.assertEqual(self.relation('refuses', status), [(SQL, ({'type': 'text', 'value': 'C1'},))])
        with self.assertRaisesRegex(ValueError, 'Cube Core answers a case stated as refused'):
            self.relation('refuses', (SQL + '\nLIMIT 10000', ['C1']))
        # Another status or a body that is not Cube's error document is not a refusal
        # (a negative status here answers with a page), and an unstated refusal fails.
        for relation, status in (('refuses', 503), ('refuses', -500), ('equal', 400), ('differs', 400)):
            with self.assertRaises(runner.urllib.error.HTTPError):
                self.relation(relation, status)

    def test_a_case_cube_core_writes_differently_needs_druid_to_reject_its_sql(self):
        other = SQL.replace('sum(a)', 'sum(a + INTERVAL 1 day)') + '\nLIMIT 10000'
        executed = self.relation('differs', (other, ['C1']))
        # Cube's SQL was put to the engine with its parameters, then the kernel's.
        self.assertEqual([sql for sql, _ in executed], [other, SQL])
        self.assertEqual(executed[0][1], ({'type': 'text', 'value': 'C1'},))
        with self.assertRaisesRegex(ValueError, 'Cube Core SQL stated as failing runs on Druid'):
            self.relation('differs', (other, ['C1']), cube_sql_runs=True)
        with self.assertRaisesRegex(ValueError, 'equals the kernel in a case stated as different'):
            self.relation('differs', (SQL + '\nLIMIT 10000', ['C1']))

    def test_the_evidence_line_counts_the_stated_exceptions(self):
        cases = [case(), case(cube_core='equal'), case(cube_core='refuses'), case(cube_core='differs')]
        self.assertEqual(runner.beyond(cases),
                         ' in 2 cases; Cube Core refuses 1 and writes SQL Druid rejects in 1')
        self.assertEqual(runner.beyond([case()]), '')

    def test_without_cube_core_only_execution_is_checked(self):
        _, executed = self.suite([case()], answer=('other', []), cube=None)
        self.assertEqual(len(executed), 1)

    def test_failures_never_carry_sql_or_server_text(self):
        runner.PROGRESS.update(stage='execution', case='x; DROP TABLE y')
        self.assertEqual(runner.failure(ValueError('SELECT secret FROM druid.sales')),
                         'ValueError at stage=execution')
        self.assertEqual(runner.failure(OSError('http://internal-host:8888')), 'OSError at stage=execution')


class ProtocolTests(unittest.TestCase):
    def test_parameters_travel_apart_and_typed(self):
        bodies = []

        def ask(endpoint, path, body, timeout):
            bodies.append((path, body))
            return [['a'], [1]]

        self.assertEqual(runner.execute('http://x', SQL, 60, (
            {'type': 'text', 'value': "o'k"}, {'type': 'number', 'value': 2},
            {'type': 'bool', 'value': True}), SESSION, ask), (['a'], [[1]]))
        path, body = bodies[0]
        self.assertEqual(path, '/druid/v2/sql')
        self.assertEqual(body['query'], SQL)
        self.assertEqual(body['context'], SESSION)
        self.assertEqual(body['parameters'], [{'type': 'VARCHAR', 'value': "o'k"},
                                              {'type': 'DOUBLE', 'value': 2},
                                              {'type': 'BOOLEAN', 'value': True}])
        for bad in ({'type': 'null'}, {'type': 'text', 'value': 1}, {'type': 'number', 'value': True}):
            with self.assertRaisesRegex(ValueError, 'unsupported manifest parameter'):
                runner.parameter(bad)
        with self.assertRaisesRegex(ValueError, 'invalid query response'):
            runner.execute('http://x', SQL, 60, (), SESSION, lambda *a: {'error': 'x'})

    def test_expected_cells_take_druid_form(self):
        self.assertEqual(runner.cell({'timestamp': '2026-10-01T00:00:00'}), '2026-10-01T00:00:00.000Z')
        self.assertEqual(runner.cell(None), None)
        for bad in ({'timestamp': '2026-10-01'}, [1]):
            with self.assertRaisesRegex(ValueError, 'unsupported expected cell'):
                runner.cell(bad)

    def test_a_manifest_session_may_name_a_druid_context_key(self):
        manifest = {'schema': 1, 'dialect': 'druid', 'session': SESSION,
                    'cases': [{key: case()[key] for key in runner.MANIFEST.CASE_KEYS}]}
        self.assertEqual(runner.MANIFEST.validated(manifest, 'druid', runner.MANIFEST.CASE_KEYS)[1], SESSION)
        sources = dict(manifest, model='cubes: []', data_sources=['warehouse'],
                       cases=[case(), case(cube_core='refuses'), case(cube_core='differs')])
        emit = lambda *a, **k: type('Output', (), {'stdout': runner.json.dumps(sources)})()
        cases = runner.MANIFEST.compiled_sources('druid', emit)[0]
        self.assertEqual([item['cube_core'] for item in cases], ['equal', 'refuses', 'differs'])
        sources['cases'] = [case(cube_core='faster')]
        with self.assertRaisesRegex(ValueError, 'unsupported execution manifest'):
            runner.MANIFEST.compiled_sources('druid', emit)
        # The plain manifest states no relation: there is nothing to compare it with.
        with self.assertRaises(ValueError):
            runner.MANIFEST.validated(dict(manifest, cases=[dict(manifest['cases'][0], cube_core='refuses')]),
                                      'druid', runner.MANIFEST.CASE_KEYS)
        manifest['session'] = {'bad key': 'x'}
        with self.assertRaises(ValueError):
            runner.MANIFEST.validated(manifest, 'druid', runner.MANIFEST.CASE_KEYS)


class EngineTestsTests(unittest.TestCase):
    def test_they_run_after_the_manifest_with_the_tier_loader_and_enter_the_evidence(self):
        order, loaded = [], []

        def tests(engine, endpoint, cases, load):
            order.append(engine)
            load('REPLACE one')
            return 2

        runner.PROGRESS.clear()
        runner.everything('http://127.0.0.1:1', [case()], SESSION, None,
                          lambda *arguments: order.append('manifest'), tests,
                          lambda endpoint, statement: loaded.append((endpoint, statement)))
        self.assertEqual(order, ['manifest', 'druid'])
        self.assertEqual(loaded, [('http://127.0.0.1:1', 'REPLACE one')])
        self.assertEqual(runner.PROGRESS['engine_tests'], 2)

    def test_a_failure_is_reported_at_its_stage_without_a_case(self):
        def tests(*arguments):
            raise ValueError('engine tests failed')

        runner.PROGRESS.clear()
        with self.assertRaises(ValueError) as raised:
            runner.everything('http://127.0.0.1:1', [case()], SESSION, None,
                              lambda *arguments: runner.PROGRESS.update(case='equals'), tests)
        self.assertEqual(runner.failure(raised.exception), 'engine tests failed at stage=engine-tests')


if __name__ == '__main__':
    unittest.main()
