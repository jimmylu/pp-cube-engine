# Design

The browser gateway and the session, for the pages of the product's first step. The owner chose this as the next piece of work on 2026-12-09: the gateway is designed here and in `docs/design/semantic-layer.md` 7.5, and one change builds it afterwards. Nothing is built by this change.

## What is decided

Decided by the owner on 2026-12-09, each as recommended:

| # | Question | Decision |
| --- | --- | --- |
| 1 | Where does it run? | A fourth process, `ppcube-gateway`, from the same image as the other three, with a deployment and a secret of its own. Not a module of the metric service, which would give the process that holds engine connections a listener for browsers |
| 2 | Where does a session live? | In a cookie encrypted and authenticated with the gateway's key. Nothing on the server: three replicas need no shared store, and the cluster has none to offer |
| 3 | How do the services learn who asks? | They do not, in the first build. The gateway holds the two read tokens and sends no caller. Identity in requests is designed later, together with roles and grants |
| 4 | Who serves the pages? | The gateway, from a directory of the image, at the same origin as the API |

The rest of this document describes the gateway as decided.

## Where it stands

```
browser ──cookie──▶ ppcube-gateway ──TLS, read token──▶ ppcube-metric-service ──▶ engines
                         │
                         └────────TLS, read token──▶ ppcube-catalogue-service ──▶ repository
                         │
                         └── OpenID Connect ──▶ the organisation's identity provider
```

The gateway is the only process a browser reaches. It fronts the metric service and the catalogue service and not the compile service, which no page uses. It is given no engine, no repository and no write, and it changes neither service: both keep their gRPC interface and their token, and a Java or Python caller keeps calling them directly.

## Signing in

The authorization code flow of OpenID Connect, with PKCE, a `state` and a `nonce`:

1. `GET /auth/login` writes a short-lived cookie with the `state`, the `nonce` and the PKCE verifier, encrypted as the session is, and redirects to the provider's authorization endpoint with the client id, the redirect URI, `scope=openid profile` and the code challenge.
2. The provider sends the person back to `GET /auth/callback?code=&state=`. The gateway checks the `state` against the cookie, exchanges the code at the token endpoint with the client secret and the verifier, verifies the ID token's signature against the provider's keys, its issuer, audience, expiry and `nonce`, and reads `sub` and `name` (or `preferred_username`) from it.
3. It writes the session cookie, clears the login cookie and redirects to `/`.

The provider's tokens are not kept: the gateway needs nothing of the provider after the callback, and the browser never sees them. The deployer supplies the issuer, from which the endpoints and keys are discovered, the client id, the client secret and the redirect URI.

## The session

One cookie, `__Host-ppcube-session`: `HttpOnly; Secure; SameSite=Lax; Path=/`. Its value is the subject, the display name, the issuer, the issue time and the end time, encrypted and authenticated with a key the gateway reads at start from `session.key`. The browser can neither read nor forge it; a replica needs only the key to read it, so the replicas share nothing.

| Holds | Does not hold |
| --- | --- |
| subject, display name, issuer, issued at, ends at | groups, the provider's tokens, any grant |

It lasts eight hours and is not renewed in silence; signing out (`POST /auth/logout`) clears it. A person removed at the provider keeps the session until it ends, and a stolen cookie is good until it ends: this is what a stateless session costs, and it is accepted for eight hours. Every session is ended at once by restarting the gateway with a new key.

`SameSite=Lax` lets the callback's redirect carry the cookie and stops a cross-site `POST` from carrying it. The second guard is the header `X-Ppcube-Request: 1` on every request that is not a `GET`: another origin cannot set a custom header without a preflight, and the gateway answers no preflight and sends no CORS header.

## The API

One path for each call of the two services, under `/api/v1`, with the business line and the version in the path. The table is in 7.5. What the gateway does with a request:

1. Reject it with `401` without a valid session, and with `400` when a path segment is not a plain name or `kind` is not one of `dimension`, `dataset`, `view`, `business-metric`, `technical-metric`, `baseline`.
2. Build the gRPC request from the path and the query string, or, for `Check` and `Compute`, from the body passed on as it came.
3. Call the service over TLS with its read token, read from `metric.token` or `catalogue.token`.
4. Translate the result: an answer is `200`, a refusal `422` with `{"refusal": …}`, a failure `502` with `{"failure": …}`; a service that does not answer in time is `504`, one that cannot be reached `503`. Identifiers, kinds and outcomes keep the services' names. A field the services carry as a JSON string becomes a JSON value, parsed and not interpreted.
5. Set `Cache-Control: no-store` on every answer.

`Compute` is waited for 90 seconds, longer than the metric service waits for an engine, which is the connection's timeout, 60 seconds in `deploy/metric-service.yaml`. If the browser goes away first the gateway drops the call; the metric service does not yet stop the computation (7.2).

## The pages

With `--web-root <dir>` the gateway serves the files of that directory at the origin's root and answers any path that is neither under `/api` nor `/auth` nor a file with `index.html`, so the front end routes on the client. Without the flag it serves the API alone, which is how it runs until there is a front end. One origin: the cookie needs no cross-origin allowance, and the front end needs no configured address.

## Protection, log, metrics

As the services: beyond this host the listener needs `--tls-cert` and `--tls-key`; a metrics endpoint on a port of its own, without a token; a drain on a signal. One line of log per request holds the method, the route with its values replaced by their names (`/api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}`), the status, the duration and the subject. No query, value, definition, name or mail address is logged. The metrics are `ppcube_gateway_requests_total{route,outcome}`, `ppcube_gateway_sessions_started_total` and `ppcube_gateway_build_info{version}`.

## What the deployer supplies

| Supplies | As |
| --- | --- |
| The image, by digest | `deploy/gateway.yaml` |
| `tls.crt`, `tls.key`, `session.key`, `oidc.client_secret`, `metric.token`, `catalogue.token` | the secret `pp-cube-engine-gateway` |
| The issuer, the client id, the redirect URI | arguments |
| The addresses of the two services and the authority that signed their certificates | arguments and a file of the secret or a config map |

## What exists, and what is new

Exists and is used as it is:

- `pp-semantic-service` and `pp-semantic-catalogue-service`: the proto files, which the gateway's client stubs are generated from; the token, TLS, health check, metrics endpoint, log line and drain, whose shape the gateway repeats.
- `deploy/metric-service.yaml` and `deploy/catalogue-service.yaml`: the shape of the deployment, the secret, the disruption budget and the probes.
- The image: a fourth binary is added to it, as the third was.

New:

- The gateway crate and its binary: the OpenID Connect client, the cookie and its key, the routes, the two gRPC clients, the translation of results to JSON, the static files, the log and the metrics.
- `deploy/gateway.yaml` and the secret.
- A section of `docs/deployment.md`.

## Risks

- **A JSON shape of its own.** The gateway's bodies are the proto messages as JSON with the documents parsed. If the proto changes the bodies change with it; the front end is in this repository, so both move in one change.
- **The key.** A leaked `session.key` lets anyone forge a session for eight hours until the gateway is restarted with a new key. The key lives in the secret with the TLS key, which carries the same risk today.
- **The provider.** Discovery, keys and the token endpoint are the provider's; a provider that is down stops sign-in and not the sessions that exist.

## What it does not do

- It does not know who may see what. Every person signed in reaches what the two read tokens reach. Roles, grants and row-level scope come with the second step of the product.
- It sends no caller to the services. How they learn who asks is decided with identity in requests (decision 33).
- It does not say which version is in effect; the front end shows the newest version of a line and says so (decision 15).
- It takes no phrase, calls no generative model, limits no person by rate, and keeps no token of a person beyond the sign-in.
