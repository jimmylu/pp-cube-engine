## MODIFIED Requirements

### Requirement: Baseline SQL and joins
Validation SHALL restrict cube sql to one single-table row-level SELECT, forbid aggregation outside measures, permit `many_to_one`, `one_to_one` and `one_to_many` joins, and restrict expressions to own-cube columns and declared members. Every rule of a join SHALL hold for a `one_to_many` join as for the others: a declared target, a primary key at both ends and one join per pair of cubes, in either direction. SQL validation SHALL NOT rewrite the text.
#### Scenario: B0-VALID-002 Forbidden SQL constructs
- **WHEN** cube sql independently contains multiple statements, aggregation, DISTINCT, window functions, joins, subqueries, set operations or common table expressions
- **THEN** validation rejects each case at the sql field while accepting a single-table projection with a row predicate
#### Scenario: B0-VALID-003 Unsupported model features
- **WHEN** models use many_to_many, undeclared member references, reduce_by, case or pre-aggregations
- **THEN** validation rejects each with the offending field or reference rather than silently ignoring it
#### Scenario: B0-VALID-004 Expression constraints
- **WHEN** a dimension or segment expression contains an aggregate function, or a member expression reaches another cube's column other than through a declared member
- **THEN** validation rejects each at the expression's field
#### Scenario: B2-VALID-001 A one_to_many join validates
- **WHEN** a model declares a one_to_many join, and another lacks a primary key at one of its ends, declares a second join between the same pair of cubes, or names a relationship outside the three
- **THEN** the first validates without issues, the next two report the join at its path, and the last reports the relationship field
