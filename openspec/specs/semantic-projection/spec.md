# semantic-projection Specification

## Purpose
Turn checked semantic assets into the Cube model the kernel compiles and the binding file the metric service reads, deterministically, and refuse what cannot be projected instead of guessing.

## Requirements

### Requirement: A Cube model the kernel accepts
Projection SHALL turn a catalogue without findings into a Cube model that passes the kernel's own validation: a cube that is not public for each dataset, with a dimension for each field, the grain as primary key, a measure for each measure and a join for each join, with the relationship the dataset declares; and a view for each analysis view, with its paths and members. It SHALL return the findings of a catalogue that has any, and project nothing.
#### Scenario: P1-PROJ-001 The examples as a Cube model
- **WHEN** the example assets are projected
- **THEN** the model passes the kernel's validation, every dataset is a cube that is not public, the view is a view, and the model equals its golden file
#### Scenario: P1-PROJ-013 A one_to_many join is projected
- **WHEN** a dataset joins another `one_to_many` and the catalogue is projected
- **THEN** the projected cube declares the join with the relationship `one_to_many`, the model passes the kernel's validation, and a query over the repeated cube compiles for Presto and Doris

### Requirement: A technical metric is one member
Each technical metric SHALL be projected to one measure named by its id and taken into its view: a copy of the measure for a simple metric, a copy with a rolling window for a cumulative one, and a number over its inputs for a ratio or a derived metric, where a division by zero gives no value. An input shifted in time SHALL be a measure with a time shift by the metric's time member. The kernel SHALL compile each for Presto, Doris and Druid.
#### Scenario: P1-PROJ-002 Every example metric on three engines
- **WHEN** each example technical metric is asked by month and line of business
- **THEN** it is a member of the view, it compiles for the three engines, and the Presto SQL of all equals its golden file

### Requirement: Filters
A filter on an input SHALL narrow that input only, as a condition of a measure generated beside the input's measure. A field of another dataset SHALL be usable when the measure's dataset reaches it. A measure that carries a filter and an input on which the same filter is stated SHALL compile to the same SQL. A value SHALL become a literal of the field's data type, with a quote doubled; `notEquals` SHALL keep rows without a value.
#### Scenario: P1-PROJ-003 Stated on the input or carried by the measure
- **WHEN** one metric states a filter on its input and another uses a measure that carries it
- **THEN** the two compile to the same SQL but for the name, on the three engines
#### Scenario: P1-PROJ-005 A filter narrows its input only
- **WHEN** one input of a metric is filtered by a field of its own dataset, by fields of two datasets it reaches and by a value with a quote, and the other input is the same measure unfiltered
- **THEN** each condition is in the SQL once, the other input is summed without them, and a query without dimensions still joins the datasets the conditions are on
#### Scenario: P1-PROJ-008 Conditions
- **WHEN** a condition is written for each operator, for text, numbers and booleans, with one value and several, with a quote, a backslash, a control character and text that is not a number
- **THEN** each projected operator gives the condition its meaning in a query has, a quote is doubled, and every other case is an error

### Requirement: Mandatory filters cannot be bypassed
A dataset's mandatory filters SHALL be part of what its cube selects from, so that every statement that reads the dataset carries them.
#### Scenario: P1-PROJ-004 In every statement
- **WHEN** each example metric is compiled for the three engines, and a member of the cube is asked directly
- **THEN** the dataset is read through its mandatory filters in every statement, and never as the bare table

### Requirement: Helpers and trace
A measure generated for a filter or a shift SHALL be in no view. The measure of a technical metric SHALL carry the technical metric, the business metric and its version in `meta`, and the metric's label as its title.
#### Scenario: P1-PROJ-006 Generated measures
- **WHEN** the examples are projected
- **THEN** the helper measures exist in their cubes and are refused when asked through the view, and the measure of a metric carries its trace and the expected SQL

### Requirement: The binding file
Projection SHALL give, for each business metric, its technical metrics with larger priority first, and for each: the member to ask for, the time member, whether a query needs a period, the member that stands for each dimension of the view, the data source, the profile and the coverage; its effective definition as text; and, where it differs from the primary implementation, the computed differences and the deviation its author states. Every member it names SHALL be one the kernel compiles.
#### Scenario: P1-PROJ-007 Where each implementation is found
- **WHEN** the binding file of the examples is read and each implementation is asked by each dimension it lists, and alone
- **THEN** every such query compiles, a query without a period is refused exactly for the metrics the file says need one, every implementation carries its definition, the alternative of the example carries its one difference and its deviation, and the file equals its golden file

### Requirement: The binding file's dimensions, and reading it back
The binding file SHALL list every dimension an implementation names, with its name and type, and SHALL be read back to the value that was written. A file of another schema number SHALL be refused.
#### Scenario: P2-PLAN-005 The binding file of a release, read back
- **WHEN** the binding file a release wrote is read, written again, and read with another schema number and as text that is not the file
- **THEN** what is written again is the file byte for byte, every dimension an implementation names is listed with its name and type, and the other two are refused

### Requirement: Refusal instead of a guess
Projection SHALL refuse, naming the asset, the place and a rule: a filter with an operator or a value it does not project; a filter on an input calculated from other measures; a filter or a shift across datasets that do not reach each other; a mandatory filter on a field that is an expression; and a generated name a dataset already has. What is built on a refused metric SHALL NOT be reported again.
#### Scenario: P1-PROJ-009 What is refused
- **WHEN** assets are given each of these faults, and a catalogue has a finding of its own
- **THEN** each is refused at its place, the catalogue's finding is returned as it is, and a metric built on a refused one adds nothing

### Requirement: Determinism
The same assets SHALL give the same model and the same binding file, byte for byte, in whatever order they were given.
#### Scenario: P1-PROJ-010 Order of assets
- **WHEN** the examples are projected in their order and in reverse
- **THEN** the two projections and their serialized forms are equal

### Requirement: The model as text
Projection SHALL give a projected model as YAML without a key that has no value and without an empty list, with keys in the order of the model's structure, such that the kernel loads the text back to the same model.
#### Scenario: P1-PROJ-011 Text without empty keys
- **WHEN** the projected model of the examples is written as text and loaded by the kernel
- **THEN** the text has no key without a value, its keys are in the order a person writes them, and the loaded model equals the projected one

### Requirement: An input that counts as zero
Where an input counts as zero, the measure of the calculation SHALL read it as zero where it has no value, and the measures generated for the input itself SHALL be as they would be without it. This SHALL hold for an input that is filtered, shifted in time or another technical metric, and the kernel SHALL compile the result for Presto and Doris, and for Druid but where the input is a filtered sum, which the Druid dialect refuses.
#### Scenario: P1-PROJ-012 Read as zero by the calculation
- **WHEN** the example metrics that count an input as zero are projected, and an input shifted in time and an input that is another metric are made to count as zero
- **THEN** the calculation reads that input through `COALESCE` with zero and no other, the helper of the input equals that of the same input elsewhere, a denominator still gives no value where it is zero, and the statements of Presto and Doris carry the zero, as do Druid's but for a filtered sum, which is refused by name
