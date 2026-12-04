# Tasks

## 1. The checks

- [x] 1.1 The plan: five kinds of check as Cube queries on a copy of the projected model; verified by P1-CHK-001 (golden) and P1-CHK-002.
- [x] 1.2 Judging answers; verified by P1-CHK-003.
- [x] 1.3 Running a plan and the report; verified by P1-CHK-004.
- [x] 1.4 The tool `ppcube-check`; verified by P1-CHK-005.
- [x] 1.5 On a real Presto and a real Druid, with one fault for each kind of check that reads data; verified by P1-CHK-006, started by hand.

## 2. Around it

- [x] 2.1 `pp-semantic-release` offers the catalogue and the digest of asset files.
- [x] 2.2 `docs/design/semantic-layer.md` 0.13 and `docs/design/engine-kernel.md` 0.9 with their translations; the crate's README and the top README.

## Workflow follow-up

- Archived in the same pull request.
- Next: `require-checks-on-release`.
- A harness change: P1-CHK-006 and P1-RUN-006 in the remote engine tiers; the agent instructions and the glossary name the two crates and the baseline.
