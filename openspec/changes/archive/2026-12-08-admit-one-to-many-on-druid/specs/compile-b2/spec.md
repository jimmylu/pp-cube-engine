## MODIFIED Requirements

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
