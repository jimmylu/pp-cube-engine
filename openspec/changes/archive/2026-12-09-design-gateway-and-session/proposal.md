# Proposal

## Why
The product's pages run in a browser (`docs/design/product.md`, chapters 12 and 13), and a browser cannot be given the shared token of a gRPC service. Today the two services a page needs, the metric service (semantic layer 7.2) and the catalogue service (7.4), speak gRPC and admit a caller by one token each; nothing signs a person in, keeps a session, or turns a page's request into a call. The owner chose the design of this piece as the next work on 2026-12-09, and answered its four questions the same day: the design is written first, then one change builds it.

## What Changes
- `docs/design/semantic-layer.md` 0.30, with its translation: 7.5, the browser gateway and the session. Where it runs, how a person signs in, what the session is and what it does not give, what a request does, the API path for each call of the two services, how a result reads, how the pages are served, protection, log and metrics, what the deployer supplies, what it does not do. Decisions 31 to 34; the rows of 7.1 and 8.1 and the paragraph of 8.3 that name it; the open point of chapter 11.
- `docs/design/product.md` 0.8, with its translation: the rows of chapters 12 and 13 for the gateway and the session say it is designed; chapter 15 records the owner's four decisions as 19 to 22.
- No code, no dependency and no golden snapshot.

## Non-goals
- Building the gateway. The change that builds it comes after this one is merged.
- Roles, grants and row-level scope; a version in effect; sending the caller to the services, which is left to the design of identity in requests (decision 33); the front end itself.

## Capabilities

### New Capabilities
None in this change. It states no behaviour, so its `.openspec.yaml` sets `skip_specs: true`.

The change that builds the gateway declares one capability, `browser-gateway`, with scenarios `P2-GW-001` and following.

### Modified Capabilities
None.

## Impact
Design documents only. The check is the short one for documentation.
