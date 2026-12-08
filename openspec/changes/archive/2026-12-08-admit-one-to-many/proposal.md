# Proposal

## Why
A view rooted in a dimension's dataset cannot reach a fact: the baseline has `many_to_one` and `one_to_one` joins only, so a join starts at a fact and leads to one dimension. The owner decided on 2026-12-07 that a `one_to_many` join is admitted, in stages, as the next level of the baseline (semantic layer design, decision 23; 4.3), and issue #160 records the stages. This change is the first: the kernel, on Presto and Doris.

Upstream's planner supports the relationship and removes the repetition it causes: it counts by the primary key where rows repeat and aggregates a sum over rows made distinct by their keys. The kernel already runs that path for a sum over rows repeated through a `many_to_one` join.

## What Changes
- `pp-cube-model`: `Relationship` gains `one_to_many`, and the untyped validator admits it. Every rule that holds for the other two relationships holds for it: a primary key at both ends, one join per pair of cubes, a join condition that reads members of the two cubes.
- `pp-cube-adapter`: the answer to which cubes are repeated follows the tree of joins both ways. A `many_to_one` join repeats the cube it leads to and every cube joined beyond it; a `one_to_many` join repeats the cube it starts from, every cube joined before it and every cube of another branch. The planner trusts this answer, so it is held against the pinned planner's own walk for every tree of five cubes with every relationship on every join, in two orders of the joins.
- `pp-cube-adapter`: two refusals by name over repeated rows. A measure with a rolling window or a shift in time whose cube a tree repeats is refused, naming the measure. A dialect that declares it cannot answer a `one_to_many` join refuses every tree that holds one, naming the join.
- `pp-cube-adapter`: the planner's own refusal of a measure whose expression reads dimensions of several cubes, one of which a join repeats, is mapped to a named rule instead of the general one.
- `pp-cube-dialect` and the Druid dialect's data: `one-to-many` is a feature a dialect may declare it cannot answer; Druid declares it, since there the fact comes to stand on the right of a join and Druid has not been run at size with it.
- `pp-cube-service`: the comment of `JoinMeta.relationship` names the third value; the wire contract is unchanged.
- `pp-cube-conformance`: five executed cases on the retail fixture, with a `dim_sale_channel` table on the three engines and a `sale_channels` cube that joins `sales` one_to_many. They are in the manifests of Presto and Doris and refused by name in Druid's support list.
- Design: `engine-design.md` 0.8, `engine-kernel.md` 0.15 and `semantic-layer.md` 0.25, with their translations, and the README.

## Non-goals
- Druid. The join is refused there until it has executed at a real size; issue #160, stage 2.
- The semantic layer: the meta-model, the projection and the data check of a join key on the side the join starts from; issue #160, stage 3.
- A calculation over two facts through such a join as one metric: a metric over several facts is still obtained as one aggregate for each fact.
- A rolling window or a shift in time over repeated rows, which is refused by name rather than written.
- Harness paths, `vendor/`, and rework of existing test cases or fixtures beyond the one table and cube the cases need.

## Impact
A model may declare a third relationship; no model that was valid stops being so. On Presto and Doris a query that reads a cube a `one_to_many` join repeats now compiles to the planner's deduplicated form, and a query that reads only cubes no join repeats is unchanged. On Druid a query whose tree holds such a join is refused where it was refused before, as the relationship was not in the contract. Golden files gain the new cases and the five new manifest cases; the figures of the manifests change from 96 to 101 on Presto and Doris, and Druid keeps 92 compiled with nine refused.
