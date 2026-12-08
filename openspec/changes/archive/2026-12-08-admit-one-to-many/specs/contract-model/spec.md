## ADDED Requirements

### Requirement: Relationships of a join
A join's `relationship` SHALL be one of `many_to_one`, `one_to_one` and `one_to_many`; any other value SHALL fail to load, from YAML and from JSON alike. A `one_to_many` join SHALL load as declared and survive a round trip, and a dialect that does not admit it refuses the query rather than the model.
#### Scenario: B2-MODEL-001 A one_to_many join loads
- **WHEN** a model declares a one_to_many join from a channel dimension to sales, in YAML and as JSON
- **THEN** both load the same model, the relationship is `one_to_many`, and the model serializes and loads again unchanged
