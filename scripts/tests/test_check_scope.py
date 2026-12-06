"""What scripts/check.sh runs for a change of documentation only, in a repository made for the test."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
DESIGN = '# Design\n\n| Item | Value |\n| --- | --- |\n| Version | 0.3, public edition |\n\n## One\n'
DESIGN_CN = '# 设计\n\n| 项目 | 值 |\n| --- | --- |\n| 版本 | 0.3，公开版 |\n\n> 译自 [Design](../one.md)。\n\n## 一\n'


class Repository:
    """A repository with the check script, one design document and a main to compare with."""

    def __init__(self, test):
        self.root = Path(tempfile.mkdtemp())
        test.addCleanup(shutil.rmtree, self.root, True)
        (self.root / 'scripts').mkdir()
        for name in ('check.sh', 'traceability.sh'):
            shutil.copy(ROOT / 'scripts' / name, self.root / 'scripts' / name)
        self.write('docs/design/one.md', DESIGN)
        self.write('docs/design/cn/one_cn.md', DESIGN_CN)
        self.write('crates/a/src/lib.rs', 'pub fn a() {}\n')
        self.write('crates/a/README.md', '# a\n')
        self.write('Cargo.toml', '[workspace]\n')
        # Stand-ins for the tools: each says it was called, and cargo is never to be.
        self.bin = self.root / '.bin'
        self.bin.mkdir()
        self.write('.gitignore', '.bin/\n.called\n')
        for tool, body in (('typos', 'exit 0'), ('cargo', 'exit 97'), ('node', 'exit 0'),
                           ('openspec', 'if [ "$1" = --version ]; then echo 2.1.0; fi; exit 0')):
            script = self.bin / tool
            script.write_text('#!/bin/sh\necho %s "$@" >> "%s"\n%s\n' % (tool, self.root / '.called', body))
            script.chmod(0o755)
        self.git('init', '-q', '-b', 'main')
        self.git('add', '-A')
        self.git('commit', '-q', '-m', 'base')
        self.git('checkout', '-q', '-b', 'change')

    def git(self, *args):
        subprocess.run(('git', '-c', 'user.name=t', '-c', 'user.email=t@example.invalid') + args,
                       cwd=self.root, check=True, capture_output=True)

    def write(self, path, text):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)

    def check(self, mode):
        env = dict(os.environ, BASE_REF='main', PATH='%s:/usr/bin:/bin' % self.bin)
        result = subprocess.run(('scripts/check.sh', mode), cwd=self.root, env=env, text=True, capture_output=True)
        called = self.root / '.called'
        tools = called.read_text().split('\n') if called.exists() else []
        called.unlink(missing_ok=True)
        return result, [line.split(' ')[0] for line in tools if line]


class ScopeTests(unittest.TestCase):
    def scope(self, files, commit=True):
        repo = Repository(self)
        for path, text in files.items():
            repo.write(path, text)
        if commit and files:
            repo.git('add', '-A')
            repo.git('commit', '-q', '-m', 'change')
        result, _ = repo.check('scope')
        self.assertEqual(result.returncode, 0, result.stderr)
        return tuple(result.stdout.split())

    def test_documentation_alone_is_its_own_scope_and_needs_no_compiler(self):
        for files in (
                {'docs/guide.md': 'a guide\n'},
                {'docs/design/prototype/index.html': '<p>', 'docs/design/prototype/app.js': 'var a;\n'},
                {'crates/a/README.md': '# a, again\n'},
                {'README.md': 'x\n', 'openspec/changes/archive/c/.openspec.yaml': 'skip_specs: true\n'},
                {'openspec/specs/s/spec.md': '## Requirements\n'}):
            with self.subTest(files=sorted(files)):
                self.assertEqual(self.scope(files), ('scope=docs', 'cargo=no'))
        # Not yet committed, it is the same change.
        self.assertEqual(self.scope({'docs/guide.md': 'a guide\n'}, commit=False), ('scope=docs', 'cargo=no'))

    def test_a_document_that_a_test_reads_needs_the_compiler_for_that_test(self):
        for path in ('docs/design/one.md', 'docs/design/cn/one_cn.md', 'docs/integration-testing.zh-CN.md',
                     'tools/integration-kit/README.md'):
            with self.subTest(path=path):
                self.assertEqual(self.scope({path: DESIGN + 'more\n'}), ('scope=docs', 'cargo=yes'))

    def test_anything_else_in_a_change_makes_it_a_change_of_code(self):
        for files in (
                {'crates/a/src/lib.rs': 'pub fn b() {}\n'},
                {'docs/guide.md': 'a guide\n', 'crates/a/src/lib.rs': 'pub fn b() {}\n'},
                {'docs/guide.md': 'a guide\n', 'Cargo.toml': '[workspace]\nmembers = []\n'},
                {'scripts/check.sh.note': 'x\n'},
                {'examples/portal.json': '{}\n'},
                {'notes.markdown': 'not the extension the rule names\n'}):
            with self.subTest(files=sorted(files)):
                self.assertEqual(self.scope(files), ('scope=full', 'cargo=yes'))
        self.assertEqual(self.scope({'crates/a/src/new.rs': 'pub fn c() {}\n'}, commit=False),
                         ('scope=full', 'cargo=yes'))
        # Nothing changed, as on a push to main: everything is checked.
        self.assertEqual(self.scope({}), ('scope=full', 'cargo=yes'))


class DocumentationRunTests(unittest.TestCase):
    def run_ci(self, files, mode='ci'):
        repo = Repository(self)
        for path, text in files.items():
            repo.write(path, text)
        repo.git('add', '-A')
        repo.git('commit', '-q', '-m', 'change')
        return repo.check(mode)

    def test_a_change_of_documentation_runs_what_reads_documents_and_never_the_compiler(self):
        result, tools = self.run_ci({'docs/guide.md': 'a guide\n', 'docs/design/prototype/app.js': 'var a;\n'})
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        last = result.stdout.strip().split('\n')[-1]
        self.assertIn('check ci: PASSED — documentation only: ', last)
        for step in ('design documents and their translations', 'prototype scripts parse', 'typos',
                     'openspec validate', 'harness-only rule'):
            self.assertIn('▸ ' + step, result.stdout)
        for step in ('clippy', 'cargo deny', 'format', 'lock file', 'delivery controller tests'):
            self.assertNotIn('▸ ' + step, result.stdout)
        self.assertIn('typos', tools)
        self.assertIn('node', tools)
        self.assertNotIn('cargo', tools)
        # What was left out is said, not passed over.
        self.assertIn('tests that read documents: none of those documents changed', last)

        fast, tools = self.run_ci({'docs/guide.md': 'a guide\n'}, 'fast')
        self.assertEqual(fast.returncode, 0, fast.stdout + fast.stderr)
        self.assertIn('check fast: PASSED — documentation only: ', fast.stdout)
        self.assertEqual(tools, ['typos'])

    def test_a_design_document_is_held_to_its_translation_without_a_compiler(self):
        for change, what in (
                ({'docs/design/cn/one_cn.md': DESIGN_CN + '## 二\n'}, 'another number of headings'),
                ({'docs/design/one.md': DESIGN.replace('0.3', '0.4')}, 'is not version 0.4'),
                ({'docs/design/cn/one_cn.md': DESIGN_CN.replace('(../one.md)', '(../two.md)')}, 'does not say which'),
                ({'docs/design/two.md': DESIGN}, 'has no translation')):
            with self.subTest(what=what):
                result, tools = self.run_ci(change)
                self.assertEqual(result.returncode, 1)
                self.assertIn('FAILED', result.stderr)
                self.assertIn(what, result.stderr)
                self.assertNotIn('cargo', tools)

    def test_a_document_that_a_test_reads_runs_that_test_and_fails_without_the_upstream(self):
        # Here the upstream checkout is not there, as in a job that did not fetch it.
        result, tools = self.run_ci({'docs/design/one.md': DESIGN + 'more\n', 'docs/design/cn/one_cn.md': DESIGN_CN + '更多\n'})
        self.assertEqual(result.returncode, 1)
        self.assertIn('at "document-tests"', result.stderr)
        self.assertNotIn('cargo', tools)

    def test_a_change_of_code_is_checked_in_full(self):
        result, _ = self.run_ci({'crates/a/src/lib.rs': 'pub fn b() {}\n', 'docs/guide.md': 'a guide\n'})
        self.assertNotIn('documentation only', result.stdout + result.stderr)
        self.assertIn('▸ delivery controller tests', result.stdout)


if __name__ == '__main__':
    unittest.main()
