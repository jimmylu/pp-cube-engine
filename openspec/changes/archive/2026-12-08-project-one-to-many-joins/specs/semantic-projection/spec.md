## MODIFIED Requirements

### Requirement: A Cube model the kernel accepts
Projection SHALL turn a catalogue without findings into a Cube model that passes the kernel's own validation: a cube that is not public for each dataset, with a dimension for each field, the grain as primary key, a measure for each measure and a join for each join, with the relationship the dataset declares; and a view for each analysis view, with its paths and members. It SHALL return the findings of a catalogue that has any, and project nothing.
#### Scenario: P1-PROJ-001 The examples as a Cube model
- **WHEN** the example assets are projected
- **THEN** the model passes the kernel's validation, every dataset is a cube that is not public, the view is a view, and the model equals its golden file
#### Scenario: P1-PROJ-013 A one_to_many join is projected
- **WHEN** a dataset joins another `one_to_many` and the catalogue is projected
- **THEN** the projected cube declares the join with the relationship `one_to_many`, the model passes the kernel's validation, and a query over the repeated cube compiles for Presto and Doris
