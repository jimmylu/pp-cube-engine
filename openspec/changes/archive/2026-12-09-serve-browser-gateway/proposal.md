# Proposal

## Why
The product's pages run in a browser, and a browser cannot be given the shared token of a gRPC service. The metric service (semantic layer 7.2) and the catalogue service (7.4) exist and admit a caller by one token each; nothing signs a person in, keeps a session, or turns a page's request into a call on them. The gateway that does this was designed on 2026-12-09 (`docs/design/semantic-layer.md` 7.5; the owner's decisions 31 to 34, and 19 to 22 of the product); this change builds it.

## What Changes
- A new crate, `pp-semantic-gateway`, and its binary `ppcube-gateway`: a fourth process from the same image. It signs a person in by OpenID Connect, keeps the session as an encrypted cookie, and offers one JSON path for each call of the metric service and the catalogue service, which it calls over TLS with their read tokens. It serves the built front end from the same origin when given a directory, logs one line a request, counts requests by route and outcome, needs TLS beyond this host and drains on a signal.
- Copies of the two services' proto files in the gateway, from which only clients are generated; a test holds each copy to the service's file byte for byte. The gateway depends on neither service crate and embeds no kernel.
- `deploy/gateway.yaml`: three replicas, a secret `pp-cube-engine-gateway` of its own; `Dockerfile`: the fourth binary; `docs/deployment.md`: a section; the crate's README.
- `docs/design/semantic-layer.md` 0.31, `docs/design/product.md` 0.9 and `docs/design/engine-kernel.md` 0.18, with their translations: 7.5 and the rows that said "designed" say "built", and the kernel design's tree and table name the crate.
- Baseline level: none; this is phase P2 of the layer above the kernel. No golden snapshot changes.

## Non-goals
- Roles, grants and row-level scope: every person who is signed in reaches what the two read tokens reach.
- Sending the caller to the services, which is left to the design of identity in requests (decision 33); the services are not changed.
- A version in effect; the front end itself (`web/` does not exist yet); the compile service, which no page uses; rate limits; revoking one session.

## Capabilities

### New Capabilities
- `browser-gateway`: sign-in by OpenID Connect, the session cookie, the JSON API over the two services, the pages, protection, log and metrics, and the shipped deployment. Scenarios `P2-GW-001` to `P2-GW-008`.

### Modified Capabilities
None. `metric-service` and `catalogue-service` are called and not changed.

## Impact
New code in `crates/pp-semantic-gateway/`; `Dockerfile`; `deploy/gateway.yaml`; `docs/deployment.md`; the three design documents and their translations. The check is the full one for code. The build of the image adds one binary; the engine containers are not affected.
