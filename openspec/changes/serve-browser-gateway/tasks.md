# Tasks

Each task names how it is verified. The scenarios are `P2-GW-001` to `P2-GW-008` of `specs/browser-gateway/spec.md`.

## 1 The crate and its contracts

- [x] 1.1 `crates/pp-semantic-gateway`: the manifest, the copies of `metric.proto` and `catalogue.proto`, the build script that generates clients only. Verified: `cargo build -p pp-semantic-gateway`; `tests/contracts.rs` holds each copy to the service's file.
- [x] 1.2 `session`: the key from a file, sealing and opening with the cookie's name as additional data, the session and login structures, the cookie attributes, the time as ISO 8601. Verified: unit tests in the module (round trip, tamper, other key, expiry); `P2-GW-002`.
- [x] 1.3 `oidc`: discovery, the login redirect with PKCE, `state` and `nonce`, the exchange with basic credentials, the ID token verified by RS256 or ES256 against the JWKS, `iss`, `aud`, `exp`, `nonce`. Verified: `P2-GW-001` against the stand-in provider, each failing case.
- [x] 1.4 `upstream`: the two clients, lazy channels, TLS with a certificate authority, the read token, a deadline per call, transport errors mapped. Verified: `P2-GW-005` (late, unreachable), `P2-GW-008` (TLS).
- [x] 1.5 `json`: every message of both contracts as JSON by the rule of `design.md`. Verified: `P2-GW-003`, `P2-GW-004`, `P2-GW-005` read the shapes.
- [x] 1.6 `routes`: the session layer, the header on a `POST`, the plain-name check, the ten API routes, the three auth routes, the statuses, `Cache-Control`, the static files with the fallback. Verified: `P2-GW-002` to `P2-GW-006`.
- [x] 1.7 `telemetry` and the log line. Verified: `P2-GW-007`.
- [x] 1.8 `main.rs`: options, the loopback rule, TLS on the listener, HTTP/1.1 and HTTP/2, the metrics endpoint, the drain. Verified: `tests/process.rs` (what does not start), `P2-GW-008`.

## 2 Shipping

- [x] 2.1 `Dockerfile`: the fourth binary; `deploy/gateway.yaml`; `docs/deployment.md`, a section "The browser gateway". Verified: `P2-GW-008` starts the process with the manifest's arguments; the deployment test reads the Dockerfile.
- [x] 2.2 The crate's README: what it is, the options, the routes, the JSON rule, the statuses, what it is not yet.
- [x] 2.3 Design documents: `semantic-layer.md` 0.31 (7.5 built; 7.1, 8.1, 8.3, chapter 9), `product.md` 0.9 (chapters 12, 13), `engine-kernel.md` 0.18 (0.18 note, 5.1, 5.3 tree and table), with their translations. Verified: the manifest test of the design documents.

## 3 Delivery

- [ ] 3.1 `scripts/check.sh fast`; `scripts/dev checkpoint`.
- [ ] 3.2 `openspec validate serve-browser-gateway --strict`; archive with the spec synced to `openspec/specs/browser-gateway/spec.md`, in the same pull request.
- [ ] 3.3 `scripts/dev deliver`; report SHA, push status, PR URL and blockers.
