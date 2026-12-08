## ADDED Requirements

### Requirement: Presto joins from a dimension's dataset
Presto SHALL compile a `one_to_many` join and the measures over the rows it repeats, and its execution manifest SHALL carry the cases on it with expected rows chosen independently of the compiler.
#### Scenario: B2-PRESTO-001 One_to_many cases on Presto (T2)
- **WHEN** the five cases over the one_to_many join of the retail fixture run on a real Presto engine
- **THEN** each executes and its column names and ordered rows equal the expected result: each channel counts once per category it has a sale in, a channel without a sale is read with no value, and the two sides are aggregated apart
