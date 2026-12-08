# Notes

## Done
- `one_to_many` is a relationship of the model, validated as the other two are.
- The adapter's answer to which cubes are repeated follows the tree of joins both ways; it equals the pinned planner's own walk on every tree of five cubes with every relationship on every join, in two orders of the joins.
- A rolling window or a shift in time over repeated rows is refused by name; a tree with a `one_to_many` join is refused by name for Druid, which declares the feature; a filter on a count of repeated rows is refused for `one_to_many` as for `many_to_one`; the planner's own row-multiplication refusal is mapped to a named rule.
- Goldens for the shapes, and five executed cases on Presto and Doris, refused by name for Druid.
- The design documents, their translations and the README.

## Verified
- Every test of the workspace (`scripts/check.sh ci`).
- The answer to which cubes are repeated: 101 250 comparisons with the pinned planner's walk, all equal.

## Not verified
- The five cases on a real engine. They are in the manifests and their expected rows are worked out by hand from the fixture rows; the engine tiers run them on every relevant pull request.
- Druid at size with a `one_to_many` join: refused until it has run (issue #160, stage 2).
- The semantic layer above the kernel: the meta-model, the projection and the join-key data check (issue #160, stage 3).

## Learned
- The pinned planner computes repetition with a walk in either direction and a `visited` set; read closely it is exact, not conservative, and equal to the rule "a cube repeats when some join of the tree joins more than one row to one of its rows". Porting the rule rather than the walk made the answer testable against it.
- A query naming both cubes of a `one_to_many` join without a shared dimension needs no join at all: the planner aggregates each cube alone. A case written that way is not a case over the join, and Druid compiles it.
- The planner answers the open question of issue #160 by not joining the dimension to both facts: with the grouping on the dimension's own dimension, the dimension is read alone and each fact is joined to it in a statement of its own.
