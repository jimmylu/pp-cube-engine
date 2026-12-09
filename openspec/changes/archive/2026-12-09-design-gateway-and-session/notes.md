# Notes

## Done
- The browser gateway and the session are designed: `docs/design/semantic-layer.md` 0.30, 7.5, with its translation; the rows of `docs/design/product.md` 0.8 that stand behind the shell, with their translation.
- The change's `design.md` holds the detail: the sign-in flow step by step, what the cookie holds and does not, what a request does in order, what the deployer supplies, what exists and what is new code, the risks.
- Decisions 31 to 34 of the semantic layer and 19 to 22 of the product record what the owner decided on 2026-12-09, each as recommended: a fourth process `ppcube-gateway`; a stateless encrypted cookie; the services unchanged in the first build, the gateway holding their read tokens; the front end served from the same origin.

## Verified
- The test of design documents: each document and its translation have the same headings and version.
- Every statement about what exists was read from the code and the manifests on 2026-12-09: the two services admit a caller by one bearer token each over TLS; the metric service's wait for an engine is the connection's timeout, 60 seconds in `deploy/metric-service.yaml`; the product's 10.1 names OpenID Connect as the way in.

## Not verified
- Nothing was run against a provider, a browser or a service: this change builds nothing.

## Open
- How the services learn who asks: left to the design of identity in requests, with roles and grants (semantic layer decision 33; chapter 11).
- The change that builds the gateway starts when this one is merged.

## Learned
- The pattern of a design-only change holds: four documents, `skip_specs: true`, archived in the same pull request. The Chinese translation of `product.md` writes "经由网关" where the English has "through a gateway"; a patch that assumes the wording fails on it, so read the translation's row before writing to it.
- A stateless session cannot be revoked one at a time; the design accepts this for eight hours and names the key rotation as the way to end all sessions. If the owner wants single revocation, the session needs a store, which is the question answered the other way on 2026-12-09.
