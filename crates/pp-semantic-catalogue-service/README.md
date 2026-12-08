# pp-semantic-catalogue-service

The catalogue service: the assets of a release over gRPC, read-only. The design is [Semantic layer design](../../docs/design/semantic-layer.md), 7.4. The contract is [proto/catalogue.proto](proto/catalogue.proto).

```sh
ppcube-catalogue-service --listen 127.0.0.1:50071 \
                         --repository /mnt/semantic
```

It prints `listening <address>` when it is ready, and `metrics <address>` when it has a metrics endpoint.

A process of its own, beside the compile service ([pp-cube-service](../pp-cube-service/README.md)) and the metric service ([pp-semantic-service](../pp-semantic-service/README.md)). It embeds neither: it holds [pp-semantic-catalogue](../pp-semantic-catalogue/README.md) and nothing that speaks to an engine. It is given no connection to an engine and no write to the repository, it has a token of its own, and reading definitions does not wait behind computing.

## Calls

| Call | Does | Reaches an engine |
| --- | --- | --- |
| `ListReleases` | The versions of a business line, each with the model's digest, the number of assets of each kind and how the data checks ended | No |
| `ListObjects` | Every asset of a release, or of one kind, with what it generates | No |
| `GetObject` | One asset: the file as released, the same document as JSON, what the catalogue derives for it, and the entries of the release's check report about it | No |
| `GetGeneratedModel` | The cubes, views and binding file of the release's model: all of them as a list, or one by name with its text | No |
| `GetLineage` | The references of the release's semantic model as a graph; for a named asset, what it refers to, what refers to it, and what it rests on and what rests on it | No |

Every request but `ListReleases` names a `release`: the business line and the version. Nothing says which version is in effect yet.

## Three kinds of result

- **An answer**: identifiers, kinds and outcomes as typed fields; documents and what is derived from them as JSON strings.
- **A refusal**: the release does not have the object or the file the caller named. A code from a closed set (`UNKNOWN_OBJECT`, `UNKNOWN_FILE`) and the place in the request.
- **A failure**: the request is fine and the release cannot be opened: `RELEASE`. The message names the release and carries nothing the storage wrote.

None of the three is a gRPC error. A gRPC status is for the call itself: `UNAUTHENTICATED` without the token, `INVALID_ARGUMENT` without a release, for a kind that is not one, or for a lineage request that names a kind without an id or an id without a kind.

## Options

| Option | Is |
| --- | --- |
| `--listen` | The address. Beyond this host it needs `--tls-cert`, `--tls-key` and `--token-file` |
| `--repository` | The directory releases are in: `<line>/releases/<version>/` and `<line>/models/<version>/` |
| `--metrics-listen` | An address for `GET /metrics`, in the Prometheus text format; also what an orchestrator probes. Not encrypted and without a token: keep it inside the cluster |
| `--tls-cert`, `--tls-key` | The server's certificate and key, PEM |
| `--token-file` | A file with the bearer token callers send, at least 16 visible characters |
| `--max-releases` | How many releases are kept open; 64. The one opened first makes room |
| `--max-request-bytes` | The largest request; 1 MiB |
| `--drain-seconds` | On a signal the service reports `NOT_SERVING`, takes nothing new and lets running requests finish for this long; 30 |
| `--log` | `json` (one line a request on the error stream) or `off` |

A log line holds the call, the release, how it ended and how long it took. It holds no definition and no value, and what a caller wrote is logged only where it is a plain name.

## Metrics

| Metric | Says |
| --- | --- |
| `ppcube_catalogue_requests_total{rpc,outcome}` | Calls by how they ended: `ok`, `refused`, `invalid-argument`, `unauthenticated`, or `release` |
| `ppcube_catalogue_releases_open` | Releases kept open |
| `ppcube_catalogue_build_info{version}` | The version that runs |

The labels are the call and its outcome. No release and no object is a label or a value.

## Deploying

The image of the compile service holds this binary too; a container that is to be the catalogue service names `/usr/local/bin/ppcube-catalogue-service` as its command. [deploy/catalogue-service.yaml](../../deploy/catalogue-service.yaml) runs three replicas of it, and [Deploying and upgrading](../../docs/deployment.md) explains the manifest. On a signal the service tells its callers, lets running requests finish and exits; a client that holds a connection does not hold it back.

## Releases

A release is opened when it is first asked for, held to the digests of its record, and kept: it never changes. One that cannot be opened is not kept, so a release that is still being written is found once it is complete. A business line or a version that is not a name a release can have is refused before anything is read.

## What it is not yet

- The token admits a caller and does not identify one: every caller with the token sees every release.
- It reads no draft and no change unit, and says nothing about which version is in effect.
- It takes no phrase and does not search.
- A client library is not written; the proto file carries the Java options, so that stubs can be generated.
- The repository is a directory; a bucket is not read.

## Tests

`cargo test` calls the service over gRPC with released fixtures, starts it as a process and asks it over the network, and starts it with the arguments of the shipped manifest over TLS.
