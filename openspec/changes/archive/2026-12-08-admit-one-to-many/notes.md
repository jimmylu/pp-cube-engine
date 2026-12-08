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
- The five cases on the engines, in disposable containers, with the expected rows worked out by hand:
  - `check engines-container: PASSED — Presto 0.296, 101 live-compiled manifest cases (B0-PRESTO-003, B2-PRESTO-001); 4 engine tests of pp-semantic-execute, pp-semantic-check, pp-semantic-compute, pp-semantic-service (P1-RUN-006, P1-CHK-006, P2-COMP-005, P2-SVC-007)`
  - `check doris-container: PASSED — Doris 2.1.8, 101 live-compiled manifest cases (B0-DORIS-002, B0-DORIS-010, B0-DORIS-011, B2-DORIS-001)`
  - `check conformance: PASSED — Cube Core 1.8.28, 101 cases: SQL and parameters equal the kernel's but for Cube's default row limit, and results equal on Presto 0.296 (B0-PRESTO-002)`

## Not verified
- Druid at size with a `one_to_many` join: refused until it has run (issue #160, stage 2).
- The semantic layer above the kernel: the meta-model, the projection and the join-key data check (issue #160, stage 3).

## Learned
- The pinned planner computes repetition with a walk in either direction and a `visited` set; read closely it is exact, not conservative, and equal to the rule "a cube repeats when some join of the tree joins more than one row to one of its rows". Porting the rule rather than the walk made the answer testable against it.
- A query naming both cubes of a `one_to_many` join without a shared dimension needs no join at all: the planner aggregates each cube alone. A case written that way is not a case over the join, and Druid compiles it.
- The planner answers the open question of issue #160 by not joining the dimension to both facts: with the grouping on the dimension's own dimension, the dimension is read alone and each fact is joined to it in a statement of its own.
- A channel without a sale is a category of its own: a case that groups a measure of the repeated cube by a dimension of the fact has to expect the row whose category is null. The first run of the cases on the engines failed on three of them for that reason alone, on Presto, on Doris and against Cube Core. The engines do not agree on where a null category sorts, so those cases order by the measure and then by the category.
