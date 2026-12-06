# Tasks

## 1. The service

- [x] 1.1 The contract `ppcube.metric.v1` and `Compute`; verified by P2-SVC-001.
- [x] 1.2 Refusals and failures as results; verified by P2-SVC-002.
- [x] 1.3 `Check`, `ListMetrics`, `GetMetric`; verified by P2-SVC-003.
- [x] 1.4 The token, the bound on computations and the log; verified by P2-SVC-004.
- [x] 1.5 Releases opened once and kept up to a number; verified by P2-SVC-005.
- [x] 1.6 The process: listener, health, what it refuses to start with; verified by P2-SVC-006.
- [x] 1.7 On a real Presto and a real Druid; verified by P2-SVC-007, started by hand.

## 2. Below it

- [x] 2.1 A release is opened by names only; verified by P2-COMP-001.

## 3. Documents

- [x] 3.1 `docs/design/semantic-layer.md` 0.17 and `docs/design/engine-kernel.md` 0.12 with their translations; three READMEs.

## Workflow follow-up

- Archived in the same pull request.
- Next: the Java client.
- A harness change: `pp-semantic-service` in the list of crates whose engine tests the tiers run; the agent instructions and the glossary name the service.
- Later, each its own change: an image and a deployment for the service; identity and row-level scope; execution records.
