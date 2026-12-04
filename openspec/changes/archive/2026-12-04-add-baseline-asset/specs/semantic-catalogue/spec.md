## ADDED Requirements

### Requirement: Baselines and what names them
The business metric of a baseline SHALL exist, and each dimension of a slice SHALL exist, with a value the dimension lists where it lists its values. A baseline a technical metric names SHALL exist and be of the business metric that technical metric implements; the view SHALL have a field for every dimension the baseline is sliced by; and at least one row SHALL lie within the implementation's coverage, by period and by scope.
#### Scenario: P1-CAT-017 A baseline in a catalogue
- **WHEN** a baseline is sliced by a value its dimension does not list, by a dimension that does not exist, and by one that lists no values; names a business metric that does not exist; and when a technical metric names a baseline that does not exist or one of another business metric, or covers a period or a scope that holds none of the baseline's rows, or one that holds a single row
- **THEN** each fault is reported at the baseline or at the technical metric's `baseline.source`; a dimension without listed values takes any value; and one row within the coverage is enough
