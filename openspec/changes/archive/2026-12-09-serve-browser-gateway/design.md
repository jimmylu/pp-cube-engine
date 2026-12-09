# Design

The browser gateway as decided on 2026-12-09 (`docs/design/semantic-layer.md` 7.5; the change `design-gateway-and-session`): a fourth process, a stateless encrypted cookie, the services unchanged, the front end from the same origin. This document says how it is built.

## The crate

`crates/pp-semantic-gateway`, the binary `ppcube-gateway`. Modules:

| Module | Does |
| --- | --- |
| `session` | The key, read from a file at start; sealing and opening a session or a login state as a cookie value; the cookie attributes |
| `oidc` | Discovery of the provider's endpoints and keys from the issuer; the login redirect; the exchange of a code; verification of the ID token |
| `upstream` | The two gRPC clients: a lazy channel each, TLS with a certificate authority where the address is `https`, the read token on every request, a deadline per call |
| `json` | Every message of the two contracts as a JSON value, by the rule below |
| `routes` | The HTTP routes, the session check, the header a `POST` needs, the translation of results to statuses, the static files |
| `telemetry` | Requests by route and outcome, sessions started, the version |

The process (`main.rs`) parses options as the other services do, binds the listener, wraps it in TLS when given a certificate, serves HTTP/1.1 and HTTP/2 connections with `hyper-util`, serves the metrics endpoint as the services do, and drains on a signal.

## Decisions

**Copies of the contracts, clients only.** The gateway holds `proto/metric.proto` and `proto/catalogue.proto`, copies of the services' files, and generates clients from them. A test reads both pairs and fails if a copy differs by a byte. The alternative, depending on the service crates for their `wire` modules, links the kernel and the execution library into a process that must hold no engine and no repository; the copies keep the binary to what it does. The health protos are not copied: the gateway probes nothing.

**No new crate family.** HTTP server: `axum` on `hyper-util`, both already in the lock through `tonic`; `axum` without its default features, bodies and query strings read by hand with `serde_json` and `form_urlencoded`. TLS: `tokio-rustls` and `rustls`, the stack `tonic` uses. Cryptography: `ring`, which `rustls` uses: ChaCha20-Poly1305 for the cookie, RSA PKCS#1 SHA-256 and ECDSA P-256 for the ID token's signature, SHA-256 for the PKCE challenge, its random source for `state`, `nonce`, the verifier and nonces. HTTP client to the provider: `ureq` on `rustls`, as `pp-semantic-execute` has, run off the asynchronous threads. `base64` for the URL-safe form. No `openidconnect`, `jsonwebtoken`, `reqwest` or `tower-http`.

**The session cookie.** `__Host-ppcube-session=<base64url(nonce ‖ sealed)>; Path=/; Secure; HttpOnly; SameSite=Lax`. The sealed text is the JSON of `{sub, name, iss, iat, exp}`, encrypted and authenticated with the key; the cookie's name is the additional data, so a login cookie cannot be presented as a session. The key is 32 bytes derived by SHA-256 from the trimmed content of `session.key`, which must be at least 32 characters. The login cookie `__Host-ppcube-login` holds `{state, nonce, verifier, exp}` for ten minutes and is cleared by the callback. The end of a session is `iat` plus the hours given, eight by default; nothing extends it. `exp` is checked on every request. Every replica with the key reads every session; a new key ends every session.

**The sign-in.** `/auth/login` fetches the provider's configuration from `<issuer>/.well-known/openid-configuration` once and keeps it, so a provider that is down stops sign-in and not the sessions that exist. The redirect carries `response_type=code`, `scope=openid profile`, `client_id`, `redirect_uri`, `state`, `nonce`, `code_challenge` and `code_challenge_method=S256`. `/auth/callback` checks `state` against the login cookie, posts the code, the verifier and the redirect URI to the token endpoint with the client id and secret as HTTP basic credentials, and verifies the ID token: `alg` is RS256 or ES256, `kid` names a key of the JWKS, which is fetched again once if the key is unknown; `iss` is the issuer; `aud` holds the client id; `exp` is in the future; `nonce` is the login's. The display name is `name`, else `preferred_username`, else `email`, else the subject. The access token and refresh token of the provider are dropped.

**What a request does.** The session check is a layer on `/api`; the header check is a layer on every method but `GET`, `HEAD` and `OPTIONS`; both answer before any route. A path segment that is not a plain name (up to 128 of letters, digits, `_`, `-`, `.` and, for the line, `/`) is `400`. The route builds the request, calls the client with the deadline, and maps the result: the oneof's answer to `200`, `Refusal` to `422`, `Failure` to `502`; a transport error with the code `Unavailable` to `503`, `DeadlineExceeded`, `Cancelled` (tonic's word for a deadline the request carried and that expired) or a client timeout to `504`, and any other gRPC status to `502` with `{"error": …}` naming the code and not the message. The deadline is `--call-seconds` (15) for every call but `Compute`, which has `--compute-seconds` (90). Every answer of `/api` and `/auth` carries `Cache-Control: no-store`.

**The JSON rule.** A message is an object with its fields by their proto names; a `oneof` is the field that is set; an absent optional field is `null`; a field whose name ends in `_json` is parsed and placed under the name without the suffix (`period_json` → `period`); an enumeration is its proto name without the enum's prefix, in lower case with hyphens (`REFERENCE_KIND_READS_TABLE` → `reads-table`), and the unspecified value is `null`; `AssetKind` is written as it is in a path (`view`, `business-metric`). A `Cell` is the JSON value it holds. The rule is written in the README and holds for both contracts.

**The pages.** `--web-root` names a directory. A `GET` whose path is not under `/api` or `/auth` is resolved under it: the file if the path names one, else `index.html`. A path with a `..` segment, an empty segment or a control character is `404` before the file system is asked. Content types are given by extension for the handful a build of the front end produces; `index.html` and anything else without an extension is `no-store`, files under `assets/` are `immutable` for a year, as Vite names them by content. Without `--web-root`, `/` and every path that is not a route is `404`.

**Protection.** Beyond loopback: `--tls-cert` and `--tls-key`; the issuer, the redirect URI and both service addresses `https`; the process refuses to start otherwise. On loopback `http` is allowed for all of them, which is how the tests run. `--service-ca` names the PEM of the authority that signed the services' certificates, and a service over `https` needs it: the gateway trusts no system root for a service, so a deployer says which authority the cluster's services have. Tokens are read from files and never from arguments.

**Log and metrics.** One line as JSON: `{"event":"request","method","route","status","duration_ms","subject"}`; `route` is the matched pattern with placeholders, `/api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}`, so no value of a path is written; a request that matched no route is logged as `other`. The subject is the provider's `sub`, which the design accepts in the log. Metrics as the services': `ppcube_gateway_requests_total{route,outcome}` with the outcome the status class and the result (`answer`, `refusal`, `failure`, `unauthenticated`, `invalid`, `late`, `unreachable`, `error`), `ppcube_gateway_sessions_started_total`, `ppcube_gateway_build_info{version}`.

**The deployment.** `deploy/gateway.yaml`: three replicas, `maxUnavailable: 1`, `minAvailable: 2`, the image of the other manifests, the command `/usr/local/bin/ppcube-gateway`, the secret `pp-cube-engine-gateway` with `tls.crt`, `tls.key`, `session.key`, `oidc.client_secret`, `metric.token`, `catalogue.token`, mounted at `/etc/pp-cube-engine`; the services' addresses are their cluster names and ports, `https://pp-cube-engine-metric:50061` and `https://pp-cube-engine-catalogue:50071`; the certificate authority is a config map `pp-cube-engine-gateway-ca` mounted at `/etc/pp-cube-engine/ca`, the one place a config map is used, and it holds no secret. No volume of the repository, no connection file. Probes on the metrics port `9103`; the listener `8443`. A test starts the process with exactly these arguments, as the other deployment tests do.

## Alternatives not taken

- A session store (Redis or the repository): rejected by the owner on 2026-12-09; the cluster has none and three replicas need none.
- A signed, unencrypted cookie: the subject and name would be readable by the browser and anyone with the cookie. Encryption costs nothing more with `ring`.
- Verifying the ID token through the provider's `userinfo` endpoint instead of its keys: one more call on every login and a dependency on the provider at every sign-in anyway; the keys are the standard way.
- Serving the gateway through `tonic`'s server with HTTP/1 accepted: it would reuse the services' TLS code but a gRPC server's defaults (its fallback, its content types) are not a web server's. `hyper-util` is the same stack one layer down.

## Validation

- `tests/gateway.rs`: the two services in-process on loopback over plain HTTP, a stand-in engine, a stand-in provider that publishes a configuration and an ES256 key and signs ID tokens with the `nonce` a test asks for; a browser stand-in on `ureq` that follows no redirect and keeps the cookies it is given. Scenarios `P2-GW-001` to `P2-GW-007`.
- `tests/contracts.rs`: the proto copies equal the services' files.
- `tests/deployment.rs`: the manifest's facts, the Dockerfile, and the process started with the manifest's arguments against the two services over TLS with a test certificate; the signal. `P2-GW-008`.
- `tests/process.rs`: what does not start, and why.

## Risks

- **A provider's quirks.** Some providers put the client id alone in `aud` and some add `azp`; some sign with RS256 only. The verification accepts both algorithms and an `aud` that is a string or an array. A provider that uses another algorithm is refused with a clear log line; adding one is a small change.
- **Clock skew.** `exp` of the ID token is checked with sixty seconds of leeway; the session's own times are the gateway's.
- **The cookie's size.** Under 400 bytes for a long name; browsers allow 4 KiB.
- **A leaked key** forges sessions until the gateway is restarted with another key, as the design accepts.
