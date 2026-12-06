# Proposal

## Why
A metric can be computed from the command line, by someone on the machine that holds the repository and the connection file. A caller in another process, which is every caller there will be, has no way in. The owner decided on 2026-12-06 that the metric service is a process of its own which embeds the kernel, that the compile service stays compile-only, and that a request names its version; and that execution on Doris waits, which makes this the third change of the compute loop.

## What Changes
- A crate `pp-semantic-service` and a binary `ppcube-metric-service`: a gRPC service `ppcube.metric.v1.MetricService` with `Compute`, `Check`, `ListMetrics` and `GetMetric`, and the standard health protocol.
- Three results that are not transport errors: an answer, a refusal, a failure of a step.
- The host: TLS and a bearer token beyond loopback, a bound on queries computed at once, releases opened once and kept up to a number, one log line a request, drain on a signal.
- `Snapshot::open` takes a business line and a version only as names a release can have. Before, a name with `..` was joined into a path; from a request that would have read outside the repository. `pp-semantic-release` exports the two checks it already had.
- The designs: `semantic-layer.md` 0.17 (7.2 as built, decisions 13 to 16), `engine-kernel.md` 0.12 (a fourteenth crate), and their translations.

## Non-goals
- Client libraries: the next change, Java first.
- The caller's identity: row-level scope, permissions by metric, quotas by caller.
- Execution records and the basis by a number; available dimensions and dimension values.
- Which version is in effect, switching and rollback.
- A metrics endpoint, an image and a deployment manifest for this service.
- The engine tests in the remote engine tiers: a harness change.
- Sharing host code with the compile service. The two are kept apart on purpose for now.

## Capabilities
### New Capabilities
- `metric-service`: the metric service's contract and its host.
### Modified Capabilities
- `metric-compute`: a release is opened by names only.

## Impact
New `crates/pp-semantic-service`, with `tonic`, `prost` and `tokio` as the compile service has them; no crate new to the workspace's lock file but its own. `crates/pp-semantic-compute` (name check), `crates/pp-semantic-release` (two functions public). Two designs and their translations, three READMEs. The compile service, its contract and its image are not touched.
