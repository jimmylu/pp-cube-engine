# Tasks

## 1. The query and the plan

- [x] 1.1 The contract of a query and its check; verified by P2-PLAN-001.
- [x] 1.2 The plan: the implementation, the Cube query, the columns; every plan compiled on the release's model for three dialects; verified by P2-PLAN-002 and its golden.
- [x] 1.3 The choice among implementations and the reasons; verified by P2-PLAN-003.
- [x] 1.4 Refusals of what the release does not have; verified by P2-PLAN-004.

## 2. The binding file

- [x] 2.1 Dimensions in the file, and reading it back; verified by P2-PLAN-005 and P1-PROJ-007's golden.

## 3. Documents

- [x] 3.1 `docs/design/semantic-layer.md` 0.15 and `docs/design/engine-kernel.md` 0.10 with their translations; the crate's README and the top README.

## Workflow follow-up

- Archived in the same pull request.
- Next: `add-metric-compute`.
- A harness change, later: the agent instructions and the glossary name the crate; two READMEs and two test files still say the engine tests are started by hand.
