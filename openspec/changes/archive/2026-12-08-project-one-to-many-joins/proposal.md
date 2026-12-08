# Proposal

## Why
The third stage of issue #160: the semantic layer above the kernel. The kernel admits a `one_to_many` join since the first stage, but the layer cannot carry one: the meta-model's closed set of relationships is `many_to_one` and `one_to_one`, the projection maps those two, and the join-key data check asks the target of a join, or both ends when it is one to one. A dataset rooted in a dimension's dataset that reaches a fact cannot be written as an asset.

## What Changes
- `pp-semantic-model`: `Relationship` gains `one_to_many` and the shape's closed set gains the word, so the JSON Schema derived from the same statement allows it. Every other rule of a join is unchanged: a dataset joins another once and never itself, and the join keys name its own fields.
- `pp-semantic-projection`: a join is projected with the relationship its dataset declares, `one_to_many` included; the projected model still passes the kernel's own validation.
- `pp-semantic-check`: the join-key check asks the side that has to be unique. For `many_to_one` that is the target, for `one_to_one` both ends, and for `one_to_many` the side the join starts from, as the design says (semantic layer design, 4.3).
- Specs: `semantic-meta-model`, `semantic-projection` and `data-checks`; the design document and its translation.

## Non-goals
- Druid (issue #160, stage 2), where the kernel still refuses the join by name.
- New executed cases in the engine manifests. The layer's own tests carry this: the projection is compiled by the kernel in the projection crate's tests, and the plan of the checks is asserted without an engine.
- The product saying, where a join is declared, that a `one_to_many` join makes the view's rows the dimension's rows. That is a product surface, designed in `docs/design/product.md` and not built.

## Impact
An asset may declare a third relationship; no asset that was valid stops being so, and no projected model changes. A catalogue whose join is `one_to_many` gets one join-key check on the dataset that declares the join instead of one on the dataset it joins; a catalogue without such a join plans exactly what it planned.
