# compile-b2 Specification

## Purpose
Specify the third level of the kernel's baseline: a join from a dimension's dataset to a fact, and what the kernel answers over the rows such a join repeats.

## Requirements

### Requirement: Joins from a dimension's dataset to a fact
The kernel SHALL compile a `one_to_many` join as a `LEFT JOIN` from the cube that declares it, and SHALL aggregate a measure of a cube the joins repeat over the distinct primary keys of that cube for each group, as the pinned planner writes it.
#### Scenario: B2-JOIN-008 Rows of a join from a dimension's dataset
- **WHEN** a query reads a fact through a one_to_many join, and the fact has a row without a row of the dimension, and the dimension a row without a row of the fact
- **THEN** the first row is not read and the second is read with no value in the measure
#### Scenario: B2-JOIN-004 Measures over rows a one_to_many join repeats
- **WHEN** a channel dimension joins sales one_to_many, and queries take the channel budget by a sales category, the channel count by a sales category, and the sales amount by the channel name
- **THEN** the first aggregates the budget over a subquery of distinct channel keys per category, the second counts distinct channel keys, and the third aggregates the sales in one flat SELECT from the channel table
#### Scenario: B2-JOIN-005 Both sides of a one_to_many join
- **WHEN** a query takes the channel budget beside the sales amount by a sales category, the channel budget beside two facts by the channel name, and the members of a view rooted in the channel dimension
- **THEN** each side is aggregated in a common table expression of its own and combined on the grouping, the channel's own measure is read from the channel table alone, and the view compiles as the cubes behind it do

### Requirement: Repeated cubes answered both ways
The adapter SHALL answer, for every cube of the tree of joins it gives the planner, whether the joins of that tree repeat the rows of that cube, and the answer SHALL be the pinned planner's own: a `many_to_one` join repeats the cube it leads to and every cube joined beyond that one, a `one_to_many` join repeats the cube it starts from, every cube joined before it and every cube of another branch, and a `one_to_one` join repeats none.
#### Scenario: B2-JOIN-001 Every tree, every relationship
- **WHEN** the answer is compared with the pinned planner's own walk over every tree of five cubes with every relationship on every join, in the order the joins are written and in the reverse order
- **THEN** both answers are equal for every cube of every tree, and a one_to_many join from the root repeats the root and not the cube it leads to

### Requirement: Refusals over repeated rows
The kernel SHALL return unsupported without SQL, naming what it refuses, for a measure with a rolling window or a shift in time whose cube the joins repeat, for a tree that holds a `one_to_many` join a dialect declares it cannot answer, and for a filter on a count whose cube a `one_to_many` join repeats.
#### Scenario: B2-JOIN-002 A window or a shift over repeated rows
- **WHEN** a query takes a rolling window of the channel budget, or the budget shifted by a day, by a sales category with a time dimension, on Presto and on Doris
- **THEN** each returns unsupported without SQL, naming the measure and the repeated rows
#### Scenario: B2-JOIN-003 A dialect that does not admit the join
- **WHEN** a dialect that declares it cannot answer the join compiles a query that needs it, a query that reads one cube and does not need it, and the dialects the kernel ships compile the first query
- **THEN** the first returns unsupported naming the join and the dialect, the second compiles, and each shipped dialect answers the join
#### Scenario: B2-JOIN-006 A filter on a count of repeated rows
- **WHEN** a query filters on the channel count while grouping sales by a category through the one_to_many join
- **THEN** compilation returns unsupported without SQL, naming the filter member and the count
#### Scenario: B2-JOIN-007 The planner's refusal is named
- **WHEN** the planner refuses a measure whose expression reads dimensions of several cubes where a join repeats one of them
- **THEN** the kernel returns a query error naming the measure, the rule and the stage, without the planner's wording or the cubes it names
