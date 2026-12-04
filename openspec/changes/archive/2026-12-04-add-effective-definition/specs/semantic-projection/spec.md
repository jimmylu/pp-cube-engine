## MODIFIED Requirements

### Requirement: The binding file
Projection SHALL give, for each business metric, its technical metrics with larger priority first, and for each: the member to ask for, the time member, whether a query needs a period, the member that stands for each dimension of the view, the data source, the profile and the coverage; its effective definition as text; and, where it differs from the primary implementation, the computed differences and the deviation its author states. Every member it names SHALL be one the kernel compiles.
#### Scenario: P1-PROJ-007 Where each implementation is found
- **WHEN** the binding file of the examples is read and each implementation is asked by each dimension it lists, and alone
- **THEN** every such query compiles, a query without a period is refused exactly for the metrics the file says need one, every implementation carries its definition, the alternative of the example carries its one difference and its deviation, and the file equals its golden file
