## MODIFIED Requirements

### Requirement: Druid support declaration
The Druid dialect SHALL declare the query features its engine cannot answer: ungrouped queries, and another value given where a filtered sum has none, which Druid 26 drops. A query that uses one SHALL return unsupported without SQL, naming the feature; it SHALL never fail as an internal error. Query errors SHALL keep their class.
#### Scenario: B0-DRUID-002 Declared refusals
- **WHEN** a Druid query takes ungrouped rows, and others name an unknown member or cubes with two join paths
- **THEN** the first returns unsupported naming the feature, the last two return query errors, and every shared execution case is either compiled or refused this way
#### Scenario: B1-DRUID-004 Another value where a filtered sum has none
- **WHEN** a Druid query takes a formula that wraps a filtered sum in `COALESCE` with zero, and others wrap a sum that is not filtered and a filtered maximum, or take the filtered sum by itself
- **THEN** the first returns unsupported naming what Druid drops, Presto and Doris compile it with the replacement in the statement, and the others compile for Druid
