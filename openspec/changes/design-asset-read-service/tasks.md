# Tasks

- [x] 1.1 `docs/design/semantic-layer.md` 0.28 and its translation: 7.4, the assets of a release as a read service; decision 27; chapter 11.
- [x] 1.2 `docs/design/product.md` 0.6 and its translation: the rows of chapter 12 for the catalog, the generated model, lineage and the checks a release kept; the part of chapter 13.
- [ ] 2.1 The owner's answers to the three open points of `design.md`, written into 7.4.
- [ ] 3.1 The change that builds the service: capability `catalogue-service`, scenarios `P2-CAT-001` and following. It starts when this change is merged and the open points are answered.

## Workflow follow-up

- `openspec validate design-asset-read-service --strict`
- `scripts/dev checkpoint`, then `scripts/dev deliver`. The check is the short one for documentation.
- Archived when the owner has answered the three open points, in the pull request that writes the answers into 7.4.
