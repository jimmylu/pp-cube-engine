# Proposal

## Why
The metric service runs from a checkout and nowhere else: there is no image with it, no manifest, and nothing an orchestrator could probe, since its gRPC port is encrypted where it matters and it has no other. Without them it cannot be deployed, and the runnable example the owner asks of every client cannot be built on it. The owner chose on 2026-12-06 one image with two binaries.

## What Changes
- `--metrics-listen` on the metric service: `GET /metrics` in the Prometheus text format, with calls by how they ended, the computations running and their limit, the releases kept open and the version. A call that was not admitted is counted.
- The image holds `ppcube-metric-service` beside `pp-cube-service`. The entry point stays the compile service; a container that is to be the metric service names the other binary as its command.
- `deploy/metric-service.yaml`: a ConfigMap with the connection file, a Deployment of three replicas, a Service and a PodDisruptionBudget, with a secret of its own.
- `docs/deployment.md`: the metric service's deployment. The service's README: metrics and deploying.
- `docs/design/semantic-layer.md` 0.19 and its translation: 8.3 as built.

## Non-goals
- The image check of the harness exercising the metric binary in a container, and anything of the release workflow: a harness change.
- The runnable example on the metric service: the next change.
- A histogram of durations; metrics by release or by metric, which would make labels of what callers write.
- A bucket as the repository; the caller's identity; execution records; Doris.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `metric-service`: a metrics endpoint, and the shipped deployment.

## Impact
`crates/pp-semantic-service` (an option, a module of counters; `tokio`'s `io-util`), `Dockerfile` (a second binary in the same image, which grows and takes longer to build), a new `deploy/metric-service.yaml`, `docs/deployment.md`, one design and its translation, a README. The compile service, its manifest and its options are not changed. The release workflow publishes the same one image and needs no change.
