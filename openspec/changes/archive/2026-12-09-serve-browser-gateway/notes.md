# Notes

## Done
- 2026-12-09: the change is proposed on `change/serve-browser-gateway`, from `main` at `d16fc29` (the design merged as #171). Proposal, spec delta (`browser-gateway`, `P2-GW-001` to `P2-GW-008`), design and tasks written.
- 2026-12-09: `crates/pp-semantic-gateway` built, with the binary `ppcube-gateway`: `session` (sealed cookies), `oidc` (discovery, PKCE, the exchange, the ID token verified), `upstream` (the two clients over TLS with the read tokens, a deadline per call), `json` (both contracts by the rule of `design.md`), `routes` (the session layer, the header on a `POST`, the ten API routes, the three auth routes, the pages), `telemetry` and the log line, `main.rs` (options, the loopback rule, TLS, HTTP/1.1 and HTTP/2, the metrics endpoint, the drain).
- 2026-12-09: `Dockerfile` builds the fourth binary; `deploy/gateway.yaml` runs three replicas; `docs/deployment.md` has a section "The browser gateway"; the crate's README; the design documents `semantic-layer.md` 0.31, `product.md` 0.9, `engine-kernel.md` 0.18 with their translations.

## Verified
- `scripts/check.sh fast`: PASSED, 4 steps, at `d16fc29+dirty`; committed as `f1e5dd9` and pushed; Draft PR #172.
- `cargo test -p pp-semantic-gateway`: the unit tests, `tests/contracts.rs`, `tests/gateway.rs` (`P2-GW-001` to `P2-GW-007`), `tests/process.rs` (`P2-GW-007`, what does not start) and `tests/deployment.rs` (`P2-GW-008`, over TLS, stopped by SIGTERM).
- The manifest test of the design documents, after the crate was added to `engine-kernel.md` 5.3.

## Not verified
- Nothing has been run against a real provider or a browser; the tests use a stand-in provider that signs ES256 tokens, and a browser stand-in that keeps cookies and follows no redirect. RS256 verification is exercised by no test.
- The image is not built here; the deployment test starts the binary of this build with the manifest's arguments.

## Open
- `scripts/dev deliver` is the last step: the line of `scripts/check.sh ci` and the remote checks on the final head.
- The glossary (`docs/agents/glossary.md`) and `AGENTS.md` do not yet name the gateway crate: a harness path, so a harness pull request of its own, after this one.
- No front end exists; `--web-root` is tested with files written by the test, and the manifest does not pass it.

## Learned
- `axum`, `hyper-util`, `tokio-rustls`, `rustls`, `ring`, `ureq` and `base64` are already in `Cargo.lock` through `tonic` and the execution library, so the gateway adds no new crate family; `axum` is taken without its default features to keep it that way.
- The tests of a crate can start only that crate's binaries (`CARGO_BIN_EXE_*`), so the two services run in-process in the gateway's tests, as libraries in `dev-dependencies`; the gateway's own dependencies do not name them.
- `tonic` surfaces an expired `grpc-timeout` set by `Request::set_timeout` as `Code::Cancelled` ("Timeout expired") on the client side, not `DeadlineExceeded`; the gateway maps both to `504`. `design.md` says so.
- A channel made with `connect_lazy` needs a tokio runtime in scope at the time it is made, not only when it is used: `main.rs` builds the runtime first and enters it around the construction of the two clients.
- `rustls` 0.23 has no system root store without a feature the workspace does not take, so a service over `https` always needs `--service-ca`; the option is required rather than optional, and `design.md` says so.
- `ureq` 3 reads a body as text unless its `json` feature is on; the gateway parses with `serde_json` after `read_to_string`, which keeps the feature set small.
- `cargo fmt --all` fails on this workspace because it follows the path into `vendor/`; `cargo fmt` without `--all` formats the workspace crates, which is what `scripts/check.sh` runs.
