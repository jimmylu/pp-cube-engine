# Proposal

## Why
The third tier of validation, and after it the metric service, need the project to run SQL on an engine. Until now only test scripts, the integration kit and the example do: nothing in the workspace's product code speaks to an engine. This is the first of four changes that build the data checks the owner approved on 2026-12-04, and the piece the others stand on.

## What Changes
- A new crate, `crates/pp-semantic-execute`: `execute(connection, compiled, max_rows)` runs one compile result on an engine and returns its rows.
  - Presto by its HTTP statement protocol; Druid by its SQL endpoint. Both with the HTTP client the workspace already has; no new third-party package.
  - The SQL goes unchanged; parameters apart from it, typed; session properties as the engine takes them.
  - Doris is known and not executed on: `execute` says so and sends nothing.
- Connections from a file, by data source. The file names where a secret is held and never holds one.
- Errors that are a kind and carry nothing of the engine's words, a parameter's value or a credential.
- `docs/design/`: the kernel design 0.8 (a tenth crate) and the semantic layer design 0.11, with their translations.

## Non-goals
- The data checks themselves, the baseline asset and the release's use of a report: the next three changes.
- Doris, whose protocol is MySQL's and needs a client the workspace does not have: a change of its own.
- The metric service's execution: an asker's identity, permissions, quotas, cancellation by a caller, the execution basis.
- Any statement but a query. There is no way in for SQL that the kernel did not compile.

## Capabilities
### New Capabilities
- `statement-execution`: one compiled statement on an engine, and its rows.
### Modified Capabilities
None.

## Impact
New: `crates/pp-semantic-execute`. Changed: `docs/design/` and translations, `README.md`, `Cargo.lock` (one more workspace member; no new third-party package). The kernel and the service are not touched and still speak to no engine; no SQL output changes.
