# Tasks

## 1. The service

- [x] 1.1 `--metrics-listen` and the counters; verified by P2-SVC-008.

## 2. Shipping it

- [x] 2.1 The image holds both binaries; the manifest `deploy/metric-service.yaml`; verified by P2-SVC-009, which starts the service with the manifest's arguments, over TLS, and stops it by a signal.
- [x] 2.2 The image built and a container of it started as the metric service, by hand.

## 3. Documents

- [x] 3.1 `docs/deployment.md`, the service's README, `docs/design/semantic-layer.md` 0.19 with its translation.

## Workflow follow-up

- Archived in the same pull request.
- A harness change: the image check starts a container as the metric service too.
- Next: the runnable example on the metric service.
