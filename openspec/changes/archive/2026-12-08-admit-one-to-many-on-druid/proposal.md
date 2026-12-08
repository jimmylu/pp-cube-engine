# Proposal

## Why
The second stage of issue #160: Druid. The kernel refuses a `one_to_many` join there by name because the fact comes to stand on the right of a join, which Druid had not been run with. The first stage's manifest shows what the kernel writes for the five cases over such a join, and they have now been executed on Druid 26.0.0 and compared with pinned Cube Core.

## What Changes
- `templates/druid.yaml`: the dialect no longer declares `one-to-many`; the join is answered on the three engines.
- `pp-cube-dialect`: `Dialect::from_data` is public, so a caller that holds templates of its own may build a dialect the way the kernel builds its three. The adapter's refusal of a dialect that declares the feature stays, and its test now builds such a dialect.
- `pp-cube-conformance`: the Druid manifest carries the four cases; one of them states that its SQL leaves Cube Core's, where two statements are merged by a `FULL JOIN` that Cube Core does not write and Druid needs. A fifth case, the repeated cube's sum by a category asked alone, is not in the shared set: alone it is an ordered statement over a common table expression, which the Druid dialect groups and Cube Core does not, and Druid runs Cube Core's, so the comparison can state no relation for it. The sum by a category is asked beside the fact's measure instead.
- Specs: `dialect-druid`, `execution-cases`, `compile-b2`; the design documents, their translations and the README.

## Non-goals
- A join key on Druid with a `one_to_many` join in the semantic layer's data checks: the layer's checks run on Presto and Druid, and a dataset that declares such a join is checked on the side the join starts from; that is unchanged.
- Anything of the first or third stage.

## Impact
A query that needs a `one_to_many` join compiles for Druid where it was refused. The Druid manifest holds 97 cases instead of 92; two more cases state a relation to Cube Core. No Presto or Doris output changes.
