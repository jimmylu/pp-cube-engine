# pp-semantic-gateway

The browser gateway: the one process a browser talks to. It signs a person in through the organisation's OpenID Connect provider, keeps the session as a cookie it alone can read, and offers one JSON path for each call of the metric service and the catalogue service, which it calls with their read tokens over TLS. The design is [Semantic layer design](../../docs/design/semantic-layer.md), 7.5.

```sh
ppcube-gateway --listen 127.0.0.1:8443 --session-key-file session.key \
               --oidc-issuer https://issuer.example/realms/ppcube \
               --oidc-client-id ppcube-web --oidc-client-secret-file oidc.client_secret \
               --redirect-uri https://metrics.example/auth/callback \
               --metric-service https://pp-cube-engine-metric:50061 --metric-token-file metric.token \
               --catalogue-service https://pp-cube-engine-catalogue:50071 --catalogue-token-file catalogue.token \
               --service-ca ca.crt
```

It prints `listening <address>` when it is ready, and `metrics <address>` when it has a metrics endpoint.

A fourth process, beside the compile service, the metric service and the catalogue service. It embeds neither service: its clients are generated from [copies](proto/) of the two contracts, which a test holds to the services' files byte for byte. It holds no credential of an engine, reads no repository, writes nothing, and changes neither service.

## Signing in

`GET /auth/login` sends the browser to the provider's authorization endpoint: the authorization code flow with PKCE (S256), a `state` and a `nonce`, kept for ten minutes in an encrypted cookie `__Host-ppcube-login`. `GET /auth/callback` accepts the code only with that `state`, exchanges it at the token endpoint with the client secret and the verifier, verifies the ID token (signature against the provider's published keys, RS256 or ES256; issuer; audience; expiry with sixty seconds of leeway; `nonce`), writes the session cookie and sends the browser to `/`. A check that fails answers `400` and writes no session. The provider's own tokens are dropped: nothing of them reaches the browser or is kept.

The provider's configuration is read from `<issuer>/.well-known/openid-configuration` when it is first needed and kept, and its keys are fetched again once when a token names a key that is not known.

## The session

One cookie, `__Host-ppcube-session`: `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`. Its value is the JSON of the subject, display name, issuer and the times it was issued and ends, encrypted and authenticated with the key of `--session-key-file`; the cookie's name is the additional data, so a login cookie cannot be presented as a session. Nothing is kept on the server: every replica with the key reads every session, and a new key ends them all. A session ends after `--session-hours` and is not renewed in silence.

| Route | Does |
| --- | --- |
| `GET /api/v1/session` | The session: `subject`, `name`, `issuer`, `issued_at`, `ends_at`; `401` without one |
| `POST /auth/logout` | Clears the cookie; `204` |

Two checks answer before any route. A request under `/api` without a live session is `401` with no body. A request that is not a `GET`, `HEAD` or `OPTIONS` carries the header `X-Ppcube-Request: 1` or is `403`: a page of another origin cannot set a custom header without a preflight, and the gateway sends no CORS header. Every answer of `/api` and `/auth` is `Cache-Control: no-store`.

## The calls

Each path is one call on one service, sent over TLS with that service's read token. `{line}` is a business line of one to three segments; `{version}`, `{kind}` and `{id}` are plain names (up to 128 of letters, digits, `_`, `-` and `.`); `{kind}` is one of `dimension`, `dataset`, `view`, `business-metric`, `technical-metric`, `baseline`.

| Route | Call |
| --- | --- |
| `GET /api/v1/lines/{line}/releases` | `CatalogueService.ListReleases` |
| `GET /api/v1/lines/{line}/releases/{version}/objects[?kind=]` | `ListObjects` |
| `GET /api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}` | `GetObject` |
| `GET /api/v1/lines/{line}/releases/{version}/model[?name=]` | `GetGeneratedModel` |
| `GET /api/v1/lines/{line}/releases/{version}/lineage[?kind=&id=]` | `GetLineage` |
| `GET /api/v1/lines/{line}/releases/{version}/metrics` | `MetricService.ListMetrics` |
| `GET /api/v1/lines/{line}/releases/{version}/metrics/{id}` | `GetMetric` |
| `POST /api/v1/lines/{line}/releases/{version}/query/check` | `Check`; the body is the metric query as JSON, passed on as it came |
| `POST /api/v1/lines/{line}/releases/{version}/query/compute` | `Compute`; the same body |

**The JSON rule.** A message is an object with its fields by their proto names; a `oneof` is the field that is set; an absent optional field is `null`; a field whose name ends in `_json` is parsed and placed under the name without the suffix (`period_json` → `period`); an enumeration is its proto name without the enum's prefix, in lower case with hyphens (`REFERENCE_KIND_READS_TABLE` → `reads-table`), and the unspecified value is `null`; `AssetKind` is written as in a path. A `Cell` is the JSON value it holds: text, number, boolean or `null`.

**Three results and four errors.**

| Status | Body | When |
| --- | --- | --- |
| `200` | The answer | The service answered |
| `422` | `{"refusal": {code, message, at, …}}` | The service refused: the object, metric or query is not one the release has |
| `502` | `{"failure": {kind, message}}` | The service says a step failed |
| `400` | `{"error": …}` | A segment is not a plain name, or the kind is not one of the six: no service was called. Also what the service says is not a request |
| `503` | `{"error": …}` | The service cannot be reached |
| `504` | `{"error": …}` | The service did not answer within `--call-seconds`, or `Compute` within `--compute-seconds` |
| `502` | `{"error": …}` | Any other gRPC status, named by its code and not its message |

## The pages

With `--web-root`, a `GET` whose path is not under `/api` or `/auth` is resolved under that directory: the file if the path names one, else `index.html`, so the front end routes on the client. A path with a `..` or empty segment or a control character is `404` before the file system is asked. `index.html` is `no-store`; files under `assets/` are `immutable` for a year, as a Vite build names them by content. Without `--web-root` the gateway serves the API alone and `/` is `404`. The pages need no session.

## Options

| Option | Is |
| --- | --- |
| `--listen` | The address. Beyond this host it needs `--tls-cert` and `--tls-key`, and the issuer, the redirect URI and both services are `https` |
| `--metrics-listen` | An address for `GET /metrics`, in the Prometheus text format; also what an orchestrator probes. Not encrypted and without a session: keep it inside the cluster |
| `--tls-cert`, `--tls-key` | The server's certificate and key, PEM |
| `--session-key-file` | A file with the key sessions are sealed with, at least 32 characters. A new key ends every session |
| `--session-hours` | How long a session lasts; 8 |
| `--oidc-issuer` | The provider's issuer, from which its configuration is discovered |
| `--oidc-client-id`, `--oidc-client-secret-file` | The client registered at the provider, and a file with its secret |
| `--redirect-uri` | This gateway's public address followed by `/auth/callback`, as registered at the provider |
| `--metric-service`, `--catalogue-service` | The two services, `https://host:port` |
| `--metric-token-file`, `--catalogue-token-file` | Files with the read token of each, at least 16 visible characters |
| `--service-ca` | The PEM of the authority that signed the services' certificates; needed for a service over `https` |
| `--call-seconds` | How long a call on a service may take; 15 |
| `--compute-seconds` | How long `Compute` may take; 90, longer than the metric service waits for an engine |
| `--web-root` | The directory of the built front end |
| `--drain-seconds` | On a signal the gateway takes nothing new and lets running requests finish for this long; 30 |
| `--log` | `json` (one line a request on the error stream) or `off` |

A log line holds the method, the route with its values replaced by their names (`/api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}`), the status, the outcome, how long it took and the subject of the session. It holds no query, no value, no definition and no name.

## Metrics

| Metric | Says |
| --- | --- |
| `ppcube_gateway_requests_total{route,outcome}` | Requests by route template and outcome: `answer`, `refusal`, `failure`, `invalid`, `unauthenticated`, `forbidden`, `not-found`, `redirect`, `late`, `unreachable`, `error` |
| `ppcube_gateway_sessions_started_total` | Sign-ins that ended with a session |
| `ppcube_gateway_build_info{version}` | The version that runs |

No person, line, version or object is a label or a value.

## Deploying

The image of the compile service holds this binary too; a container that is to be the gateway names `/usr/local/bin/ppcube-gateway` as its command. [deploy/gateway.yaml](../../deploy/gateway.yaml) runs three replicas of it, and [Deploying and upgrading](../../docs/deployment.md) explains the manifest. On a signal the gateway takes nothing new, lets running requests finish and exits.

## What it is not yet

- It does not know who may see what: every person who is signed in reaches everything the two read tokens reach. Roles, grants and row-level scope come with identity in requests.
- It sends no caller to the services: who asks is known to the gateway alone.
- It says nothing about which version is in effect.
- It limits no person by rate, and keeps no token of a person beyond the sign-in.
- A session cannot be ended for one person before its hour: a new key ends them all.

## Tests

`cargo test` runs the gateway as a process in front of the two services in the test's process, a stand-in engine and a stand-in identity provider that signs ID tokens with a key it publishes; a browser stand-in keeps the cookies and follows no redirect. It also holds the proto copies to the services' files, starts the gateway with the arguments of the shipped manifest over TLS, and checks what it refuses to start with.
