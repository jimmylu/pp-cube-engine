## ADDED Requirements

### Requirement: Doris joins from a dimension's dataset
Doris SHALL compile a `one_to_many` join and the measures over the rows it repeats with its own identifier quoting, and its execution manifest SHALL carry the cases on it with expected rows chosen independently of the compiler.
#### Scenario: B2-DORIS-001 One_to_many cases on Doris (T2)
- **WHEN** the five cases over the one_to_many join of the retail fixture run on a real Doris engine
- **THEN** each executes and its column names and ordered rows equal the expected result, and the SQL and ordered parameters of each case equal the reviewed golden snapshot
