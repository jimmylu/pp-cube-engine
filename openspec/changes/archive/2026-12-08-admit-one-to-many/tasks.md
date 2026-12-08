# Tasks

## 1. The model

- [x] 1.1 `Relationship::OneToMany` in the contract type, and the untyped validator's list of relationships (B2-MODEL-001, B2-VALID-001).
- [x] 1.2 The scenario of unsupported model features now names `many_to_many` (B0-VALID-003).

## 2. The adapter

- [x] 2.1 The answer to which cubes are repeated follows the tree both ways, and is held equal to the pinned planner's own walk for every tree of five cubes with every relationship on every join, in two orders (B2-JOIN-001).
- [x] 2.2 A rolling window or a shift in time over repeated rows is refused by name, and so is a tree with a `one_to_many` join on a dialect that declares it cannot answer one (B2-JOIN-002, B2-JOIN-003).
- [x] 2.3 A filter on a count of repeated rows through a `one_to_many` join is refused by name (B2-JOIN-006).
- [x] 2.4 The planner's refusal of a measure over dimensions of several cubes where a join repeats one is mapped to a named rule (B2-JOIN-007).

## 3. The dialect and the service

- [x] 3.1 `one-to-many` is a feature a dialect may declare it cannot answer; the Druid dialect declares it (B2-DRUID-001).
- [x] 3.2 The service's `JoinMeta.relationship` comment names the third value.

## 4. Goldens

- [x] 4.1 The compile goldens of the shapes: the repeated cube's sum and count, the fact's measure, both sides, two facts beside the dimension, a view rooted in the dimension, and the direction of the join (B2-JOIN-004, B2-JOIN-005, B2-JOIN-008).

## 5. Executed

- [x] 5.1 The `sale_channels` cube and its table in the fixture of the three engines; five cases in the manifests of Presto and Doris, refused by name for Druid; the figures of the manifests (B2-EXEC-001, B2-PRESTO-001, B2-DORIS-001).
- [x] 5.2 The three engine tiers.

## 6. Documents

- [x] 6.1 `engine-design.md` 0.8, `engine-kernel.md` 0.15, `semantic-layer.md` 0.25, their translations and the README.
