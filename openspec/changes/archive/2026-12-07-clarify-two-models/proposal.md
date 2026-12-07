# Proposal

## Why
The owner asked two questions on 2026-12-07 and asked for the answers to be stated in the design. Whether the idea is that the semantic model is the product's own, for editing and governing, and the Cube model is what a release compiles it to, for translating queries, which a user does not see or need to care about. And whether lineage and the content projected onward should be derived from the semantic model or from the Cube model. The design implied both answers and stated neither.

## What Changes
- `docs/design/semantic-layer.md` 0.21, with its translation: a ninth principle, that one model is authored and the rest is generated; in 4.3, the two models and their one authority: the Cube model is made at release and not at run time, is not written and not read back, need not be known, and lineage, impact and the content projected to the context service are derived from the released semantic assets as its siblings; in 1.3, that what is pushed is taken from the semantic assets.
- `docs/design/product.md` 0.4, with its translation: in 5.6 which model a person works in and why the generated one is shown read-only; in 5.7 that lineage is read from the semantic model.

## Non-goals
- Any change of behaviour. Projection, the binding file and the release are as built.
- Letting the Cube model be authored, which would change the boundary and is the owner's to decide.

## Impact
Design documents only.
