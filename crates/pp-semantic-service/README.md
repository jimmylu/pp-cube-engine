# pp-semantic-service

The metric service: queries by business metric over gRPC, computed on releases. The design is [Semantic layer design](../../docs/design/semantic-layer.md), 7.1 and 7.2. The contract is [proto/metric.proto](proto/metric.proto).

```sh
ppcube-metric-service --listen 127.0.0.1:50061 \
                      --repository /mnt/semantic --connections connections.yaml
```

It prints `listening <address>` when it is ready, and `metrics <address>` when it has a metrics endpoint.

A process of its own. The compile service ([pp-cube-service](../pp-cube-service/README.md)) goes on compiling and holds no credential of an engine; this one embeds the kernel as a library, reads releases from the repository and holds the connections. The two share no code and no port.

## Calls

| Call | Does | Reaches an engine |
| --- | --- | --- |
| `Compute` | Plans, compiles and executes a query; answers with rows and their basis | Yes |
| `Check` | Says how a query would be answered, or why it cannot be | No |
| `ListMetrics` | The business metrics of a release, with their implementations in the order they are tried | No |
| `GetMetric` | One business metric with its implementations side by side: profile, coverage, dimensions, what each computes and in what it differs from the primary | No |

Every request names a `release`: the business line and the version. Nothing says which version is in effect yet. The query is the JSON of [pp-semantic-metric](../pp-semantic-metric/README.md).

## Three kinds of result

- **An answer**: columns by the id of a dimension or of the business metric, rows of typed cells, and `basis_json`, the basis of [pp-semantic-compute](../pp-semantic-compute/README.md).
- **A refusal**: the query cannot be answered, and the caller can correct it. A code from a closed set, the place in the query, and for no fitting implementation every implementation with its reasons.
- **A failure**: the query is fine and a step failed: `RELEASE`, `NO_CONNECTION`, `COMPILE`, `EXECUTE`, `ANSWER`. The message names the step and carries no SQL, no parameter's value, no credential and nothing an engine wrote.

None of the three is a gRPC error. A gRPC status is for the call itself: `UNAUTHENTICATED` without the token, `INVALID_ARGUMENT` without a release, `RESOURCE_EXHAUSTED` when the service is computing as much as it may.

## Options

| Option | Is |
| --- | --- |
| `--listen` | The address. Beyond this host it needs `--tls-cert`, `--tls-key` and `--token-file` |
| `--repository` | The directory releases are in: `<line>/releases/<version>/` and `<line>/models/<version>/` |
| `--connections` | The connection file of [pp-semantic-execute](../pp-semantic-execute/README.md). It holds no secret; it names the variable or the file that does |
| `--metrics-listen` | An address for `GET /metrics`, in the Prometheus text format; also what an orchestrator probes. Not encrypted and without a token: keep it inside the cluster |
| `--tls-cert`, `--tls-key` | The server's certificate and key, PEM |
| `--token-file` | A file with the bearer token callers send, at least 16 visible characters |
| `--max-computing` | How many queries are computed at once; 8. One more is turned away at once, not queued |
| `--max-releases` | How many releases are kept open; 64. The one opened first makes room |
| `--max-request-bytes` | The largest request; 1 MiB |
| `--drain-seconds` | On a signal the service reports `NOT_SERVING`, takes nothing new and lets running requests finish for this long; 30 |
| `--log` | `json` (one line a request on the error stream) or `off` |

A log line holds the call, the release, the request's id, how it ended and how long it took. It holds no query, no value and no credential, and what a caller wrote is logged only where it is a plain name.

## Metrics

| Metric | Says |
| --- | --- |
| `ppcube_metric_requests_total{rpc,outcome}` | Calls by how they ended: `ok`, `refused`, `busy`, `unauthenticated`, or the step that failed (`release`, `no-connection`, `compile`, `execute`, `answer`) |
| `ppcube_metric_computing`, `ppcube_metric_computing_limit` | Queries being computed now, and `--max-computing`. At the limit, callers are turned away as `busy` |
| `ppcube_metric_releases_open` | Releases kept open |
| `ppcube_metric_build_info{version}` | The version that runs |

The labels are the call and its outcome. No release, metric or query is a label or a value.

## Deploying

The image of the compile service holds this binary too; a container that is to be the metric service names `/usr/local/bin/ppcube-metric-service` as its command. [deploy/metric-service.yaml](../../deploy/metric-service.yaml) runs three replicas of it, and [Deploying and upgrading](../../docs/deployment.md) explains the manifest. On a signal the service tells its callers, lets running requests finish and exits; a client that holds a connection does not hold it back.

## Releases

A release is opened when it is first asked for, held to the digests of its record, and kept: it never changes. One that cannot be opened is not kept, so a release that is still being written is found once it is complete. A business line or a version that is not a name a release can have is refused before anything is read.

## What it is not yet

- The token admits a caller and does not identify one: no row-level scope, no permission by metric, no quota by caller.
- No execution is recorded, so the basis cannot be asked for afterwards by a number.
- Available dimensions and dimension values are not offered.
- A Java client is in [clients/java](../../clients/java/README.md); for other languages a caller generates stubs from the proto.
- Doris: computing on a Doris data source fails as `EXECUTE`, since statements are not executed on Doris yet.
- The repository is a directory; a bucket is not read.

## Tests

`cargo test` calls the service with a stand-in engine, and starts it as a process and asks it over the network. `tests/engines.rs` starts the process against a real Presto and a real Druid; it is not run by `cargo test`, as its first lines say.
