# Tasks

- [x] 1.1 `docs/design/semantic-layer.md` 0.30 and its translation: 7.5, the browser gateway and the session; the rows of 7.1 and 8.1 and the paragraph of 8.3 that name it; decisions 31 to 34; the open point of chapter 11.
- [x] 1.2 `docs/design/product.md` 0.8 and its translation: the rows of chapters 12 and 13 for the gateway and the session; decisions 19 to 22 of chapter 15, as the owner decided on 2026-12-09.
- [x] 2.1 The owner's answers to the four questions, written into 7.5 and chapter 15 on 2026-12-09: a fourth process; a stateless encrypted cookie; the services unchanged in the first build; the front end served from the same origin.

## Workflow follow-up

- `openspec validate design-gateway-and-session --strict`
- `scripts/dev checkpoint`, then `scripts/dev deliver`. The check is the short one for documentation.
- Archived in the same pull request.
- The change that builds the gateway follows this one: capability `browser-gateway`, scenarios `P2-GW-001` and following.
