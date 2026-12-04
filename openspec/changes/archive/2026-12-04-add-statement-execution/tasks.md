# Tasks

## 1. Execution

- [x] 1.1 Connections and the connection file (`config.rs`); verified by P1-RUN-001.
- [x] 1.2 Presto (`presto.rs`); verified by P1-RUN-002 and P1-RUN-003 against a stand-in, and by P1-RUN-006 on Presto 0.296.
- [x] 1.3 Druid (`druid.rs`); verified by P1-RUN-004 against a stand-in, and by P1-RUN-006 on Druid 26.0.0.
- [x] 1.4 An engine not executed on; verified by P1-RUN-005.

## 2. Documents

- [x] 2.1 The crate's README; `README.md`.
- [x] 2.2 The kernel design 0.8 and the semantic layer design 0.11, with their translations; verified by the tests that hold the design to the workspace.

## Workflow follow-up

- Archived in the same pull request.
- Next, as approved: the baseline as an asset; then the data checks, which use this crate; then the release's use of their report.
- With the data checks: a harness change so that the engine tiers run the tests on real engines.
- `AGENTS.md` and the glossary name three crates of the layer; a harness pull request once the four changes are in.
