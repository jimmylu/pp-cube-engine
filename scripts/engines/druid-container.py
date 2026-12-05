#!/usr/bin/env python3
"""Provision one disposable, pinned Druid, execute the live-compiled manifest on it
and compare every case's SQL with pinned Cube Core's Druid dialect.

Druid's startup is the cost of this tier, so execution (B0-DRUID-004) and the Cube
Core comparison (B0-DRUID-003) share one engine. Nothing here is published.
"""
import importlib.util
import json
import math
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import uuid

ROOT = Path(__file__).resolve().parents[2]
# Druid 26.0.0, the version in production: its linux/amd64 manifest, not a mutable tag.
VERSION = '26.0.0'
IMAGE = 'apache/druid@sha256:9a3a07819058693b29bb5fc145e071c3b3a1f551960640529a60ad5198f29b59'
COMPARISON = 'B0-DRUID-003'
# What the cases need of the engine beyond the image's smallest example configuration.
# SQL-compatible NULLs: by default Druid 26 stores a NULL number as 0 and a NULL string
# as empty, and the expectations are those of the other engines.
COMMON = ('druid.generic.useDefaultValueForNull=false',)
# Two exact distinct counts in one query need three merge buffers; the example has two.
QUERYING = ('druid.processing.numMergeBuffers=6',)
SERVICES = ('coordinator-overlord', 'broker', 'router', 'historical', 'middleManager')
TYPES = {'text': 'VARCHAR', 'number': 'DOUBLE', 'bool': 'BOOLEAN'}

SPEC = importlib.util.spec_from_file_location('cube_core', ROOT / 'scripts/engines/cube-core.py')
CUBE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CUBE)
MANIFEST = CUBE.MANIFEST

# Only locally authored, fixed messages may enter public failure evidence.
SAFE_FAILURES = CUBE.SAFE_FAILURES | frozenset({
    'unsupported execution manifest', 'malformed execution case', 'unsupported manifest parameter',
    'unsupported expected cell', 'unsupported fixture statement', 'HTTP redirects are not supported',
    'invalid query response', 'Druid returned a query error', 'unexpected result size',
    'result differs from the case expectation', 'unexpected engine version',
    'Druid did not become ready', 'ingestion task failed', 'ingestion task did not finish',
    'ingested segments were not served', 'ingested columns were not known to SQL',
    'Cube Core answers a case stated as refused',
    'Cube Core SQL equals the kernel in a case stated as different',
    'Cube Core SQL stated as failing runs on Druid',
}) | MANIFEST.ENGINE_TEST_FAILURES
# Where a run stopped, for the fixed failure line: a stage and a public case name.
PROGRESS = {}


def failure(error):
    """A fixed category, the stage and the case; never SQL, an endpoint or a server message."""
    message = str(error)
    category = (message if type(error) in (ValueError, TimeoutError) and message in SAFE_FAILURES
                else type(error).__name__)
    name = str(PROGRESS.get('case', ''))
    return (category + ' at stage=' + PROGRESS.get('stage', 'setup')
            + (' case=' + name if re.fullmatch(r'[A-Za-z0-9_]{1,64}', name) else '')
            + (' statement=%d' % PROGRESS['statement'] if PROGRESS.get('stage') == 'fixture'
               and type(PROGRESS.get('statement')) is int else '')
            + (' http=%d' % PROGRESS['http'] if message == 'Druid returned a query error'
               and type(PROGRESS.get('http')) is int else ''))


def docker(*args, input=None, timeout=60):
    result = subprocess.run(['docker', *args], input=input, text=True, capture_output=True,
                            timeout=timeout, check=True)
    return (result.stdout + (result.stderr if args[0] == 'logs' else '')).strip()


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise ValueError('HTTP redirects are not supported')


def call(endpoint, path, body=None, timeout=60):
    """One bounded request to the disposable engine; a refusal is a fixed category."""
    request = urllib.request.Request(
        endpoint + path, data=None if body is None else json.dumps(body).encode('utf-8'),
        headers={'Content-Type': 'application/json'})
    try:
        with urllib.request.build_opener(NoRedirect).open(request, timeout=timeout) as response:
            return json.load(response)
    except urllib.error.HTTPError as error:
        # The status is a number of the protocol, not server text; it tells a service
        # that is not up yet (503) from a statement the engine refused (400).
        PROGRESS['http'] = error.code
        error.close()
        raise ValueError('Druid returned a query error') from None


def parameter(item):
    """A manifest parameter as Druid's SQL API takes it, apart from the statement."""
    kind, value = item.get('type'), item.get('value')
    if set(item) != {'type', 'value'} or kind not in TYPES:
        raise ValueError('unsupported manifest parameter')
    if ((kind == 'text' and isinstance(value, str))
            or (kind == 'bool' and isinstance(value, bool))
            or (kind == 'number' and isinstance(value, (int, float)) and not isinstance(value, bool)
                and math.isfinite(value))):
        return {'type': TYPES[kind], 'value': value}
    raise ValueError('unsupported manifest parameter')


def cell(value):
    """An expected cell in the form Druid's SQL API returns it."""
    if isinstance(value, dict):
        stamp = value.get('timestamp')
        if list(value) != ['timestamp'] or not isinstance(stamp, str) or len(stamp) != 19 or stamp[10] != 'T':
            raise ValueError('unsupported expected cell')
        return stamp + '.000Z'
    if isinstance(value, list):
        raise ValueError('unsupported expected cell')
    return value


def execute(endpoint, sql, timeout=60, parameters=(), session=None, ask=call):
    """The statement unchanged, its parameters apart, the manifest's session as query context."""
    body = {'query': sql, 'resultFormat': 'array', 'header': True, 'context': dict(session or {})}
    if parameters:
        body['parameters'] = [parameter(item) for item in parameters]
    result = ask(endpoint, '/druid/v2/sql', body, timeout)
    if (not isinstance(result, list) or not result
            or any(not isinstance(row, list) for row in result)):
        raise ValueError('invalid query response')
    if len(result) > 1001:
        raise ValueError('unexpected result size')
    return result[0], result[1:]


def segments(endpoint, table, ask=call):
    result = ask(endpoint, '/druid/v2/sql', {
        'query': 'SELECT "version", is_available, is_overshadowed FROM sys.segments WHERE datasource = ?',
        'parameters': [{'type': 'VARCHAR', 'value': table}], 'resultFormat': 'array'})
    if not isinstance(result, list):
        raise ValueError('invalid query response')
    return result


def load(endpoint, statement, ask=call, pause=time.sleep, attempts=300):
    """One fixture statement: a SQL ingestion that replaces a whole datasource.

    It is loaded when a segment version that did not exist before is served, no older
    one is, and SQL knows every column it wrote. Counting rows instead would pass on the
    data of the fixture before; and the broker learns a new datasource or column a
    moment after its segment is served, until when a query on it is an error."""
    match = re.match(r'REPLACE INTO "([a-z][a-z0-9_]*)" OVERWRITE ALL SELECT (.+?) FROM TABLE\(', statement)
    names = [re.findall(r'"([a-z_][a-z0-9_]*)"', item) for item in match.group(2).split(', ')] if match else []
    if not names or not all(names):
        raise ValueError('unsupported fixture statement')
    table, written = match.group(1), {found[-1] for found in names}
    before = {row[0] for row in segments(endpoint, table, ask)}
    task = ask(endpoint, '/druid/v2/sql/task', {'query': statement})
    identifier = task.get('taskId') if isinstance(task, dict) else None
    if not isinstance(identifier, str) or not re.fullmatch(r'[A-Za-z0-9_-]+', identifier):
        raise ValueError('invalid query response')
    for attempt in range(attempts):
        try:
            status = ask(endpoint, '/druid/indexer/v1/task/' + identifier + '/status')['status']['status']
        except (KeyError, TypeError):
            raise ValueError('invalid query response') from None
        if status == 'SUCCESS':
            break
        if status == 'FAILED':
            raise ValueError('ingestion task failed')
        if attempt == attempts - 1:
            raise TimeoutError('ingestion task did not finish')
        pause(1)
    for attempt in range(attempts):
        rows = segments(endpoint, table, ask)
        if (any(row[0] not in before and row[1] == 1 for row in rows)
                and not any(row[0] in before and row[1] == 1 and row[2] == 0 for row in rows)):
            break
        if attempt == attempts - 1:
            raise TimeoutError('ingested segments were not served')
        pause(1)
    for attempt in range(attempts):
        known = ask(endpoint, '/druid/v2/sql', {
            'query': "SELECT COLUMN_NAME FROM INFORMATION_SCHEMA.COLUMNS "
                     "WHERE TABLE_SCHEMA = 'druid' AND TABLE_NAME = ?",
            'parameters': [{'type': 'VARCHAR', 'value': table}], 'resultFormat': 'array'})
        if not isinstance(known, list):
            raise ValueError('invalid query response')
        if written <= {row[0] for row in known}:
            return
        pause(1)
    raise TimeoutError('ingested columns were not known to SQL')


def refusal(error):
    """Cube Core's own answer that it cannot write the SQL: status 400 or 500 with its
    JSON error document. Seen on 1.8.28: 400 for an approximate distinct count, 500 for
    a date bin. Anything else, a proxy page or a dropped connection, is a failed run."""
    if error.code not in (400, 500):
        return False
    try:
        document = json.load(error)
    except ValueError:
        return False
    return isinstance(document, dict) and isinstance(document.get('error'), str)


def compare(endpoint, cube, case, session, run, ask):
    """The case's stated relation to Cube Core's Druid dialect, held to the letter.

    The kernel may leave Cube's SQL only where it does better. `refuses`: Cube Core
    answers the query with an error of its own. `differs`: its SQL is not the kernel's, and
    Druid rejects it."""
    relation = case.get(MANIFEST.RELATION_KEY, 'equal')
    try:
        sql, params = ask(cube, CUBE.cube_query(case))
    except urllib.error.HTTPError as error:
        with error:
            if relation == 'refuses' and refusal(error):
                return
        raise
    if relation == 'refuses':
        raise ValueError('Cube Core answers a case stated as refused')
    if relation == 'differs':
        if sql == CUBE.expected_sql(case):
            raise ValueError('Cube Core SQL equals the kernel in a case stated as different')
        if any(not isinstance(value, str) for value in params):
            raise ValueError('unsupported Cube Core parameter')
        try:
            run(endpoint, sql, 60, tuple({'type': 'text', 'value': value} for value in params), session)
        except ValueError as error:
            if str(error) == 'Druid returned a query error':
                return
            raise
        raise ValueError('Cube Core SQL stated as failing runs on Druid')
    if sql != CUBE.expected_sql(case):
        raise ValueError('Cube Core SQL differs from the kernel')
    if params != [item.get('value') for item in case['params']]:
        raise ValueError('Cube Core parameters differ from the kernel')


def suite(endpoint, cases, session, cube=None, run=execute, fixture=load, ask=None):
    """Every case: loaded fixture, the kernel's SQL returns the expected rows and, with
    Cube Core, the case's relation to Cube's SQL holds."""
    ask = ask or CUBE.cube_sql
    loaded = None
    for case in cases:
        PROGRESS.update(stage='fixture', case=case['name'])
        if case['fixture'] != loaded:
            for index, statement in enumerate(case['fixture'], 1):
                PROGRESS['statement'] = index
                fixture(endpoint, statement)
            loaded = case['fixture']
        if cube:
            PROGRESS['stage'] = 'cube-core-sql'
            compare(endpoint, cube, case, session, run, ask)
        PROGRESS['stage'] = 'execution'
        columns, rows = run(endpoint, case['sql'], 60, tuple(case['params']), session)
        if columns != case['columns'] or rows != [[cell(value) for value in row] for row in case['rows']]:
            raise ValueError('result differs from the case expectation')


def everything(endpoint, cases, session, cube=None, verify=suite, tests=MANIFEST.engine_tests, fixture=load):
    """The manifest, then the engine tests on the same engine with their fixture loaded again."""
    verify(endpoint, cases, session, cube)
    PROGRESS.update(stage='engine-tests', case='')
    print('Druid container: running the engine tests of the crates above the kernel', flush=True)
    PROGRESS['engine_tests'] = tests('druid', endpoint, cases, lambda statement: fixture(endpoint, statement))


def script():
    """Every Druid service and its ZooKeeper in the one container, by the image's own scripts."""
    conf = 'conf/druid/single-server/nano-quickstart'
    lines = ['cd /opt/druid', 'export DRUID_LOG_DIR=/tmp/log']
    lines += ["printf '\\n%s\\n' >> %s/_common/common.runtime.properties" % (line, conf) for line in COMMON]
    lines += ["printf '\\n%s\\n' >> %s/%s/runtime.properties" % (line, conf, service)
              for line in QUERYING for service in ('broker', 'historical')]
    lines += ['bin/run-zk conf > /tmp/zk.out 2>&1 &']
    lines += ['bin/run-druid %s %s > /tmp/%s.out 2>&1 &' % (service, conf, service) for service in SERVICES]
    return '\n'.join(lines + ['wait'])


def serving(endpoint, ask):
    """Whether the engine can do everything a fixture and a case ask of it.

    The broker answering a constant is the first of the services, not the last. A
    fixture's first statement reads the segments the coordinator knows and gives the
    overlord an ingestion task that a worker runs; each of them is up in its own time."""
    return (ask(endpoint, '/druid/v2/sql', {'query': 'SELECT 1 AS probe'}, 5) == [{'probe': 1}]
            and isinstance(ask(endpoint, '/druid/v2/sql', {
                'query': 'SELECT COUNT(*) AS segments FROM sys.segments', 'resultFormat': 'array'}, 5), list)
            and ask(endpoint, '/druid/coordinator/v1/isLeader', None, 5) == {'leader': True}
            and ask(endpoint, '/druid/indexer/v1/isLeader', None, 5) == {'leader': True}
            and bool(ask(endpoint, '/druid/indexer/v1/workers', None, 5)))


def ready(endpoint, ask=call, pause=time.sleep, attempts=120):
    """Every service a run needs answers, and the router reports the pinned version."""
    for attempt in range(attempts):
        try:
            if serving(endpoint, ask):
                break
        except (OSError, ValueError):
            pass
        if attempt == attempts - 1:
            raise TimeoutError('Druid did not become ready')
        pause(5)
    status = ask(endpoint, '/status', None, 5)
    if not isinstance(status, dict) or status.get('version') != VERSION:
        raise ValueError('unexpected engine version')


def run(cases, session, model=None, data_sources=(), command=docker, verify=everything, await_ready=ready,
        start_cube=None):
    """Only remove the uniquely named containers created by this invocation."""
    start_cube = start_cube or CUBE.start_cube
    PROGRESS.update(stage='provision')
    command('info', '--format', '{{.ServerVersion}}', timeout=15)
    print('Druid container: pulling pinned amd64 image', flush=True)
    command('pull', '--platform', 'linux/amd64', IMAGE, timeout=900)
    if model is not None:
        print('Druid container: pulling pinned Cube Core ' + CUBE.CUBE_VERSION + ' image', flush=True)
        command('pull', '--platform', 'linux/amd64', CUBE.CUBE_IMAGE, timeout=900)
    name = 'cube-druid-' + uuid.uuid4().hex
    owned, cube_name = False, None
    try:
        with tempfile.TemporaryDirectory() as directory:
            owned = True
            command('create', '--name', name, '--platform', 'linux/amd64',
                    '--publish', '127.0.0.1::8888', '--memory', '6g',
                    '--entrypoint', 'bash', IMAGE, '-c', script())
            print('Druid container: starting engine', flush=True)
            command('start', name)
            ports = json.loads(command('inspect', '--format', '{{json .NetworkSettings.Ports}}', name))
            endpoint = 'http://127.0.0.1:' + str(int(ports['8888/tcp'][0]['HostPort']))
            cube = None
            if model is not None:
                PROGRESS['stage'] = 'cube-core'
                Path(directory).chmod(0o755)
                file = Path(directory) / 'model.yml'
                file.write_text(model)
                file.chmod(0o644)
                print('Druid container: starting Cube Core', flush=True)
                # Cube needs a dialect to write SQL; it never connects to the engine.
                cube_name, cube = start_cube(command, directory, list(data_sources), database={
                    'DB_TYPE': 'druid', 'DB_URL': 'http://127.0.0.1:8888', 'DB_USER': 'cube'})
            PROGRESS['stage'] = 'readiness-version'
            print('Druid container: waiting for query readiness and exact version', flush=True)
            await_ready(endpoint)
            print('Druid container: executing live-compiled manifest', flush=True)
            verify(endpoint, cases, session, cube)
    finally:
        for container in (cube_name, name if owned else None):
            if container:
                # Cleanup failure is itself a failed run, never a passing evidence line.
                print('Druid container: removing owned container', flush=True)
                command('rm', '--force', container, timeout=30)


def beyond(cases):
    """The stated exceptions for the evidence line: cases the kernel answers and Cube Core does not."""
    count = lambda relation: sum(case.get(MANIFEST.RELATION_KEY) == relation for case in cases)
    refused, different = count('refuses'), count('differs')
    if not refused and not different:
        return ''
    return (' in %d cases; Cube Core refuses %d and writes SQL Druid rejects in %d'
            % (len(cases) - refused - different, refused, different))


def main():
    comparing = '--no-cube-core' not in sys.argv[1:]
    try:
        # Compile before provisioning, so a compiler failure never starts an engine.
        print('Druid container: compiling execution manifest', flush=True)
        if comparing:
            CUBE.pinned()
            cases, session, model, data_sources = MANIFEST.compiled_sources('druid')
        else:
            (cases, session), model, data_sources = MANIFEST.compiled_manifest('druid'), None, ()
        run(cases, session, model, data_sources)
    except Exception as error:
        print('check druid-container: FAILED — ' + failure(error), file=sys.stderr)
        return 1
    print('check druid-container: PASSED — Druid %s, %d live-compiled manifest cases (%s)%s%s'
          % (VERSION, len(cases), MANIFEST.scenarios(cases),
             MANIFEST.engine_tests_evidence(PROGRESS.get('engine_tests', 0)),
             '; Cube Core %s Druid SQL and parameters equal the kernel\'s but for Cube\'s default '
             'row limit%s (%s)' % (CUBE.CUBE_VERSION, beyond(cases), COMPARISON) if comparing else
             '; Cube Core comparison not run'))
    return 0


if __name__ == '__main__':
    sys.exit(main())
