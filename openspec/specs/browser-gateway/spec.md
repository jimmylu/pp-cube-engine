# browser-gateway Specification

## Purpose
Give a browser one process to talk to: a gateway that signs a person in through the organisation's OpenID Connect provider, keeps the session as a cookie it alone can read, and offers one JSON path for each call of the metric service and the catalogue service, which it calls with their read tokens over TLS. It serves the built front end from the same origin, logs no value and no person beyond the subject, and is a fourth process of the same image.

## Requirements

### Requirement: Signing in by OpenID Connect
`GET /auth/login` SHALL send the browser to the provider's authorization endpoint with the authorization code flow, PKCE (S256), a `state` and a `nonce`, kept in a short-lived encrypted cookie. `GET /auth/callback` SHALL accept a code only with that `state`, exchange it with the client secret and the verifier, verify the ID token's signature, issuer, audience, expiry and `nonce`, write the session cookie and send the browser to `/`. A check that fails SHALL write no session.

#### Scenario: P2-GW-001 A person signs in
- **WHEN** a browser is sent to log in, the provider sends it back with the code and the `state` it was given, and the provider answers the exchange with an ID token signed by a published key, for this client, with the `nonce` of the login
- **THEN** the login's redirect names the authorization endpoint with the client id, the redirect URI, a code challenge of the S256 method, a `state` and a `nonce`; the exchange carries the code verifier whose challenge was sent; the callback answers with the session cookie, `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/` and the `__Host-` prefix, and sends the browser to `/`; and a callback with another `state`, with an ID token signed by another key, for another client, expired, or with another `nonce` writes no session

### Requirement: The session is a cookie the gateway alone can read
The session SHALL be one cookie holding the subject, display name, issuer and the times it was issued and ends, sealed with a key read at start; nothing SHALL be kept on the server. `GET /api/v1/session` SHALL answer with those five; without a valid session a request SHALL be `401`. A session SHALL end at the hour given and not be renewed in silence; `POST /auth/logout` SHALL clear it. A request that is not a `GET` SHALL carry `X-Ppcube-Request: 1` or be `403`; no CORS header SHALL be sent.

#### Scenario: P2-GW-002 A session is kept, checked and ended
- **WHEN** the session is asked for with the cookie the callback wrote, with no cookie, with a cookie whose text was changed, with one sealed by another key, and with one whose end has passed; a request that is not a `GET` is sent with and without the header; and the person signs out
- **THEN** the first answers with the subject, the display name, the issuer, and when it was issued and ends; the other four are `401` with no body of the services; the request without the header is `403` and with it is answered; the sign-out clears the cookie and the session is `401` afterwards; and no answer carries an `Access-Control-Allow-Origin` header

### Requirement: The catalogue over JSON
The gateway SHALL offer `GET /api/v1/lines/{line}/releases`, `.../releases/{version}/objects?kind=`, `.../objects/{kind}/{id}`, `.../model?name=` and `.../lineage?kind=&id=`, each one call on the catalogue service over TLS with its read token. An answer SHALL be the service's answer as JSON: enumerations as the service names them, in lower case with hyphens and without their prefix; `kind` as in the path; a document carried as a JSON string as a JSON value.

#### Scenario: P2-GW-003 The pages of the catalog read through the gateway
- **WHEN** a signed-in browser asks for the releases of a line, the objects of a release and of one kind, one dataset, the files of the model and then one of them by name, and the lineage of the release and of one object
- **THEN** each answer is `200` with the catalogue service's answer in JSON, the dataset's definition and facts as JSON values, the model file's text where a name was given, the lineage's focus where an object was named; and each carries `Cache-Control: no-store`

### Requirement: Metrics over JSON
The gateway SHALL offer `GET /api/v1/lines/{line}/releases/{version}/metrics`, `.../metrics/{id}`, `POST .../query/check` and `POST .../query/compute`, each one call on the metric service with its read token. The body of a `POST` SHALL be passed to the service as it came and not read. An answer of `Compute` SHALL carry the columns, the rows with each cell as a JSON text, number, boolean or null, and the basis as a JSON value. The gateway SHALL wait longer for `Compute` than for the other calls.

#### Scenario: P2-GW-004 A metric is read, checked and computed
- **WHEN** a signed-in browser lists the metrics of a release, asks for one, checks a query by business metric and computes it on a stand-in engine
- **THEN** the list and the metric are the service's answers as JSON; the check is `200` with the plan; and the computation is `200` with the columns by id and kind, the rows as JSON values and the basis as a JSON value

### Requirement: Three results and four errors
An answer SHALL be `200`. A refusal of either service SHALL be `422` with `{"refusal": …}` and a failure `502` with `{"failure": …}`, each with the code or kind named as the service names it. A path segment that is not a plain name, or a `kind` that is not one of the six, SHALL be `400` with `{"error": …}` before any service is called. A service that does not answer in time SHALL be `504`, and one that cannot be reached `503`, each with `{"error": …}`.

#### Scenario: P2-GW-005 Refused, failed, invalid, late or unreachable
- **WHEN** an object the release does not have and a metric it does not have are asked for; a release that is not there is asked for; a path names a version that is not a plain name and a kind that is not one of the six; a query is computed on a metric service that does not answer within the gateway's time; and the catalogue is asked for while the catalogue service cannot be reached
- **THEN** the first two are `422` with the refusal's code and message; the release is `502` with the failure's kind; the path is `400` and no service was called; the late one is `504`; and the unreachable one is `503`

### Requirement: The pages from the same origin
Given a web root, the gateway SHALL serve its files at the root of the origin and answer any path that is not under `/api` or `/auth` and names no file with `index.html`, and a path that leaves the root SHALL be `404`. Without a web root the gateway SHALL serve the API alone and answer `/` with `404`. The pages SHALL need no session; `index.html` SHALL carry `Cache-Control: no-store`.

#### Scenario: P2-GW-006 The front end is served, or not
- **WHEN** a gateway with a web root is asked for `/`, a file of the root, a path that names no file and a path with `..`, and a gateway without a web root is asked for `/`
- **THEN** the first three answer with `index.html`, the file and `index.html`, the fourth is `404`, and the last is `404`

### Requirement: Protection, a log and a metrics endpoint
Beyond loopback the listener SHALL need TLS and the issuer and the services' addresses SHALL be `https`, or the gateway SHALL refuse to start. One log line per request SHALL hold the method, the route with its values replaced by their names, the status, the duration and the subject, and no query, value, definition or name. With a metrics address the gateway SHALL answer `GET /metrics` in the Prometheus text format, and no person, line, version or object SHALL be a label or a value.

#### Scenario: P2-GW-007 Logged and counted, and nothing of a person in it
- **WHEN** a signed-in browser reads an object and asks for a session, and the metrics are scraped
- **THEN** each log line holds the method, the route as `/api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}` and `/api/v1/session`, the status, a duration and the subject, and none holds the line, the version, the id or the display name; and the metrics hold `ppcube_gateway_requests_total` by route and outcome, `ppcube_gateway_sessions_started_total` and `ppcube_gateway_build_info` and no label or value that names a person, a line, a version or an object

### Requirement: A fourth process of the same image
The image SHALL hold `ppcube-gateway` beside the three services, and `deploy/gateway.yaml` SHALL run three replicas of it with a secret `pp-cube-engine-gateway` of its own, replaced one at a time, probed on its metrics port, and given no engine and no repository. Started with the manifest's arguments the process SHALL serve over TLS, call the two services over TLS with the certificate authority it is given, and on a signal let running requests finish and exit within the grace period.

#### Scenario: P2-GW-008 The shipped deployment starts
- **WHEN** the gateway is started with the arguments of `deploy/gateway.yaml`, pointed at a metric service and a catalogue service that serve over TLS with a test certificate, and is then sent the signal an orchestrator sends
- **THEN** the manifest names three replicas, one unavailable at a time, at least two available, the secret `pp-cube-engine-gateway` and neither an engine nor the repository; the Dockerfile builds the fourth binary; the metrics port answers its probe; a request without a session is `401` over TLS and a signed-in request reaches the catalogue over TLS; and the process exits cleanly before the grace period ends
