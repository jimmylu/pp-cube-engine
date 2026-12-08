## MODIFIED Requirements

### Requirement: Consistency inside a dataset
A dataset SHALL name each field and measure once. Its grain, its filters, its join keys and the expression of a measure SHALL name its own fields. A count SHALL have no expression and every other aggregation one. A distinct count, an average, a minimum or a maximum SHALL NOT be additive. A dataset SHALL join another once and never itself, by many-to-one, one-to-one or one-to-many.
#### Scenario: P1-META-009 A dataset
- **WHEN** a dataset breaks each of these rules, a measure aggregates something that is not a field, and one declares a many-to-many join
- **THEN** each is reported at its place, the join as a word outside its set
#### Scenario: P1-META-017 A one-to-many join
- **WHEN** a dataset declares a join to another dataset with the relationship `one_to_many`, as YAML and as JSON
- **THEN** it loads without issues, the typed asset carries `one_to_many`, and the JSON Schema of a dataset allows the word
