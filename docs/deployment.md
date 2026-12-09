# Deploying and upgrading

The service is one stateless process that compiles and never executes SQL.
Replicas share nothing but the models they read, so it scales by adding
replicas. [deploy/kubernetes.yaml](../deploy/kubernetes.yaml) runs three of
them; this page explains it and what to do on an upgrade. The options
themselves are in the [service guide](../crates/pp-cube-service/README.md).

## A release

A release is the image `ghcr.io/jimmylu/pp-cube-engine:<version>`, for
linux/amd64 and linux/arm64, and the GitHub release of the same name with its
notes. Deploy a digest, not a tag, and verify it first:

```sh
gh attestation verify oci://ghcr.io/jimmylu/pp-cube-engine@sha256:<digest> \
  --repo jimmylu/pp-cube-engine
```

The digest is in the release notes. The image holds four binaries and no shell,
and runs as a non-root user: the compile service, which it starts by default,
and the metric service, the catalogue service and the browser gateway, which a
container names as its command.

## The manifest

`deploy/kubernetes.yaml` holds a Deployment of three replicas, a Service and a
PodDisruptionBudget. Three things are yours to supply; the file says where.

- **The image**, by the digest you verified.
- **A secret `pp-cube-engine`** with `tls.crt`, `tls.key`, `read.token` and
  `admin.token`. The service listens beyond loopback, so it requires TLS and a
  read token. Tokens are read at start: rotate by updating the secret and
  restarting the Deployment.
- **The models.** Replicas read published model versions from shared storage
  and follow it. The manifest mounts a claim `pp-cube-engine-models`, read-only, at
  `/var/lib/pp-cube-engine/models`. For an S3-protocol bucket remove that volume
  and its mount, set `--model-store` to `s3://<bucket>/<prefix>`, and give the
  pod its region and, outside AWS, its endpoint as environment variables
  (`AWS_REGION`, `AWS_ENDPOINT_URL_S3`). Credentials come from the instance
  role or from `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY` in a secret; the
  service takes none as an option. `--model-store` may be given twice to read
  a directory and a bucket at once.

And one `--data-source <name>=<dialect>` for every data source your models
name. A model on a data source without one is not offered.

What the manifest decides, and why:

| Setting | Value | Why |
| --- | --- | --- |
| Replicas | 3 | Two serve while one is replaced or lost |
| Rolling update | one unavailable, one extra | An upgrade never drops below two |
| Disruption budget | at least 2 | A node drain takes one replica at a time |
| Readiness and liveness | `GET /metrics` on 9100 | It answers once models are validated and the port is bound. The gRPC port is encrypted, which a Kubernetes gRPC probe cannot speak |
| Grace period | 45 s | Longer than `--drain-seconds 30`, so running requests finish |
| Root filesystem | read-only, non-root, no capabilities | The service writes nothing |
| CPU and memory | 2 cores, 512 Mi to 1 Gi | Starting values, not measured. One compilation uses one core; follow `--workers` |

The metrics port has no authentication. Keep it inside the cluster: scrape it
from there and do not expose it through the Service, which carries only gRPC.

**Balancing.** gRPC keeps one connection open, so a ClusterIP Service spreads
connections, not requests: a caller with one connection talks to one replica.
Callers should open several connections or balance on the client; a mesh or a
gRPC-aware proxy in front does it for them.

**Another platform.** Nothing here needs Kubernetes. Run the same image with
the same arguments under any supervisor that restarts it, sends SIGTERM to
stop it and waits 30 seconds; put a TCP or gRPC balancer in front.

## The metric service

The image holds a second binary, `ppcube-metric-service`: queries by business
metric over gRPC, which it plans, compiles and executes on an engine. It is a
second deployment, [deploy/metric-service.yaml](../deploy/metric-service.yaml),
of the same image started with another command. The compile service above is
not changed by it and is given nothing of it: the two have separate secrets,
and only the metric service holds a connection to an engine. Its options are in
its [guide](../crates/pp-semantic-service/README.md).

Yours to supply; the file says where:

- **The image**, the same digest as the compile service's.
- **A secret `pp-cube-engine-metrics`** with `tls.crt`, `tls.key`, the
  `read.token` callers send, and one file for the secret of each engine
  account. Everything is read at start.
- **The connection file**, in the ConfigMap of the manifest: for each data
  source of your releases the engine, its URL, the account, and the *file*
  that holds the account's secret. The file itself holds none, and the service
  does not start with one that does. A secret is sent only over an encrypted
  connection. Give the service an account that can read and nothing else:
  every caller with the token sees what that account sees.
- **The repository.** Releases are read from shared storage, read-only: the
  same storage the compile service reads its models from, mounted at
  `/var/lib/pp-cube-engine/repository`. A directory only; a bucket is not read yet.

| Setting | Value | Why |
| --- | --- | --- |
| Replicas, rolling update, disruption budget | 3, one at a time, at least 2 | As the compile service |
| Readiness and liveness | `GET /metrics` on 9101 | It answers once the service is bound. The gRPC port is encrypted |
| `--max-computing` | 8 | Queries computed at once in one replica. One more is turned away as `RESOURCE_EXHAUSTED`; it does not wait |
| Engine timeout | 60 s, in the connection file | How long one query waits for its engine |
| `--drain-seconds` | 75 | Longer than the engine timeout, so a query that is running when the replica is told to stop can finish |
| Grace period | 90 s | Longer than the drain |
| CPU and memory | 1 core, 512 Mi to 1 Gi | Starting values, not measured. A computation mostly waits for an engine |

Watch `ppcube_metric_requests_total` by outcome. `busy` means replicas are at
`--max-computing`: add replicas, or raise it if the engine has room.
`execute` is the engine: unreachable, too slow, or refusing. `release` is a
caller naming a version that is not in the repository, or one that is not
complete. A release is read when it is first asked for and kept, so a new
version needs no restart.

What this deployment does not do yet: it does not know who asks, so there is
no row-level scope by caller; it records no execution; and it does not
execute on Doris.

## The catalogue service

The image holds a third binary, `ppcube-catalogue-service`: what a release
holds, read over gRPC. It is a third deployment,
[deploy/catalogue-service.yaml](../deploy/catalogue-service.yaml), of the same
image started with another command. It reads the repository and nothing else:
it is given no connection to an engine, it writes nothing, and a caller cannot
change a release through it. Its options are in its
[guide](../crates/pp-semantic-catalogue-service/README.md).

Yours to supply; the file says where:

- **The image**, the same digest as the compile service's.
- **A secret `pp-cube-engine-catalogue`** with `tls.crt`, `tls.key` and the
  `read.token` callers send. Everything is read at start.
- **The repository**, as the metric service reads it: the same shared storage,
  mounted read-only at `/var/lib/pp-cube-engine/repository`.

| Setting | Value | Why |
| --- | --- | --- |
| Replicas, rolling update, disruption budget | 3, one at a time, at least 2 | As the compile service |
| Readiness and liveness | `GET /metrics` on 9102 | It answers once the service is bound. The gRPC port is encrypted |
| `--max-releases` | 64 | Releases kept open in one replica |
| `--drain-seconds` | 30 | A call reads files once and answers from memory, so nothing long is running when a replica is told to stop |
| Grace period | 45 s | Longer than the drain |
| CPU and memory | 1 core, 256 Mi to 512 Mi | Starting values, not measured |

Watch `ppcube_catalogue_requests_total` by outcome. `release` is a caller
naming a version that is not in the repository, or one that is not what its
record says it is. A release is read when it is first asked for and kept, so a
new version needs no restart.

What this deployment does not do yet: it does not know who asks, so every
caller with the token sees every release; it approves nothing; and a bucket is
not read.

## The browser gateway

The image holds a fourth binary, `ppcube-gateway`: the one process a browser
talks to. It is a fourth deployment,
[deploy/gateway.yaml](../deploy/gateway.yaml), of the same image started with
another command. It signs a person in through your OpenID Connect provider,
keeps the session as an encrypted cookie, and offers the metric service and
the catalogue service over JSON, calling each with its read token over TLS.
It is given no engine, no repository and no write. Its options are in its
[guide](../crates/pp-semantic-gateway/README.md).

Yours to supply; the file says where:

- **The image**, the same digest as the compile service's.
- **A secret `pp-cube-engine-gateway`** with `tls.crt`, `tls.key`,
  `session.key` (at least 32 characters; a new one ends every session),
  `oidc.client_secret`, `metric.token` and `catalogue.token`, the read tokens
  the two services were given. Everything is read at start.
- **A config map `pp-cube-engine-gateway-ca`** with `ca.crt`, the authority that
  signed the two services' certificates. It is the one config map, and holds
  no secret.
- **The identity provider**: the issuer, the client id and the redirect URI,
  which is the gateway's public address followed by `/auth/callback`. Register
  that URI at the provider for a confidential client with the authorization
  code flow.

| Setting | Value | Why |
| --- | --- | --- |
| Replicas, rolling update, disruption budget | 3, one at a time, at least 2 | As the compile service. The session is a cookie, so a replaced replica signs nobody out |
| Readiness and liveness | `GET /metrics` on 9103 | It answers once the gateway is bound. The listener is encrypted and needs a session |
| `--session-hours` | 8 | A session ends then and is not renewed in silence |
| `--call-seconds`, `--compute-seconds` | 15, 90 | How long one call on a service may take; `Compute` longer than the metric service waits for an engine |
| `--drain-seconds` | 90 | Not shorter than a computation, so one that is running when the replica is told to stop can finish |
| Grace period | 105 s | Longer than the drain |
| CPU and memory | half a core, 128 Mi to 256 Mi | Starting values, not measured. A request is one call and a little JSON |

Watch `ppcube_gateway_requests_total` by route and outcome. `unauthenticated`
is browsers without a session, which the front end turns into a sign-in;
`unreachable` and `late` are a service, not the gateway; `refusal` and
`failure` are the services' own answers, passed on. `ppcube_gateway_sessions_started_total`
counts sign-ins. Nothing of a person, a line or an object is a label.

Until there is a front end the image is built without one: the gateway serves
the API alone, and the manifest gives no `--web-root`.

## Upgrading

1. Read the release notes. "Breaking" lists what changes for callers.
2. Verify the new image and set its digest in the Deployment. Replicas are
   replaced one at a time; each drains its requests before it stops.
3. Watch `ppcube_build_info{kernel_version=…}` reach the new version on every
   replica, and `ppcube_requests_total` by outcome.

Two things are true during and after every upgrade:

- **Fingerprints change.** The kernel version is part of every fingerprint, so
  a cache keyed on fingerprints misses once after an upgrade even where the SQL
  is unchanged. While replicas of two versions serve, the same request can
  return two fingerprints; do not treat that as a difference in SQL.
- **Models are not touched.** Versions in the store are immutable and are read
  again by each new replica. A model version the new kernel rejects is logged
  as `model_store … rejected` and counted in
  `ppcube_model_store_rejected_versions`; the other versions are served. Check
  that metric after the first replica is up, before the rest follow. To hold a
  rollout after one replica, set `maxUnavailable: 0` and scale by hand, or use
  your platform's canary.

## Rolling back

Set the previous digest. That is all: there is no state to migrate, and the
store was not written. `kubectl rollout undo deployment/pp-cube-engine` does it.

A release is never withdrawn by moving its tag. If a version is bad, deploy the
one before it and wait for the next patch version.

Versions published to the store while the new kernel ran stay there. If one
uses something only the new kernel accepts, the old kernel rejects it by name
and serves the rest; retire it by removing its manifest, or leave it for the
fixed release.

## Losing a replica, or all of them

A replica that stops is replaced; the others keep serving and callers retry on
`UNAVAILABLE`. A full queue is `RESOURCE_EXHAUSTED`, a caller's signal to back
off or yours to add replicas. If the store cannot be reached, running replicas
keep the versions they have and `ppcube_model_store_last_scan_failed` is 1; a
replica that starts then stops at once, because it cannot list its store. So
do not restart replicas to fix a store.
