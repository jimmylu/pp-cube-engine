# semantic-catalogue Specification

## Purpose
Take loaded semantic assets together and report what does not hold between them: names that do not resolve and rules that span assets, so that a candidate is consistent before a person reviews it.

## Requirements

### Requirement: A catalogue of assets
A catalogue SHALL hold loaded assets, one for each kind and id, and give each by its id. Of two assets with one kind and id it SHALL keep the first and report the other. For a view it SHALL give the measures and fields the view offers, each with the path and dataset it comes from, and for a field the dimension it stands for: what the view says, or else what the dataset says. It SHALL read no file and no engine.
#### Scenario: P1-CAT-001 The examples as one catalogue
- **WHEN** every example asset is loaded into one catalogue and checked
- **THEN** there is no finding, and the view's measures and fields are given with their dataset, path and dimension
#### Scenario: P1-CAT-002 An asset given twice
- **WHEN** a second business metric with an id already taken is added, and a dimension with that same id
- **THEN** the second metric is reported as repeated and the first kept, and the dimension is not, since kinds do not share names

### Requirement: Findings together and in order
The check of a catalogue SHALL report every finding together. A finding SHALL name the kind and id of its asset, a path into its document, a stable rule and a message. Findings SHALL be ordered by kind in the order of reference, then by id, and the same assets SHALL give the same findings.
#### Scenario: P1-CAT-012 All kinds at once
- **WHEN** one asset of each kind is given a fault of the second tier
- **THEN** a finding for each kind is reported, in order, the same on a second check, while each document still passes the first tier

### Requirement: References to dimensions and datasets
A dimension's parent SHALL be a dimension, and following parents SHALL NOT lead back. The dimension a field stands for SHALL exist and have the field's data type. A join SHALL go to a dataset that exists and has the key field named, of the same data type as the field joined from.
#### Scenario: P1-CAT-003 Dimensions
- **WHEN** a parent does not exist, two dimensions are each other's ancestors, a field names a dimension that does not exist and one of another data type
- **THEN** each is reported at its key, the two in the cycle both, and a dimension that only points into the cycle is not
#### Scenario: P1-CAT-004 Joins
- **WHEN** a join goes to a dataset that does not exist, names a key the target lacks, or joins fields of different data types
- **THEN** each is reported at the join, and a view that walked the missing join is reported too

### Requirement: What a view takes in
The root of a view SHALL be a dataset. Each step of a path SHALL be a join of the dataset before it. A measure or field a path takes in SHALL be one of the dataset the path ends at. A dimension a view maps a field to SHALL exist and fit the field. A dimension SHALL be stood for by one field of a view only.
#### Scenario: P1-CAT-005 Views
- **WHEN** a view takes in a measure and a field that are not there, maps a field to a dimension that does not exist or does not fit, walks a join that does not exist, gives one dimension two fields, or has a root that is not a dataset
- **THEN** each is reported at its place, and a view without its root is reported once

### Requirement: What a technical metric names
The business metric a technical metric implements SHALL exist, at the version stated. Its view SHALL exist. Each input SHALL be a measure of the view or another technical metric, not both; the member of a filter SHALL be a field of the view; the time member SHALL be a time field of the view. The metric's id SHALL NOT be a member of its view. A technical metric used as an input SHALL be on the same view and SHALL NOT be built on the metric that uses it.
#### Scenario: P1-CAT-006 Names of a technical metric
- **WHEN** a technical metric implements a metric that does not exist or another version, names a view that does not exist, an input and a filter member that are not there, and a time member that is missing or not a time field
- **THEN** each is reported at its key, the version with both numbers
#### Scenario: P1-CAT-007 A technical metric built on another
- **WHEN** a metric is built on itself, two are built on each other, one is built on a metric of another view, and a metric has the id of a measure of its view
- **THEN** the cycles, the other view and the ambiguity are each reported, and the example built on another metric resolves

### Requirement: Additivity and the scope of coverage
A cumulative metric SHALL accumulate only what can be summed over time: an additive measure, or a technical metric of one input that is. Each dimension in the scope of coverage SHALL exist and be stood for by a field of the view, and a value SHALL be one of the dimension's when the dimension lists its values.
#### Scenario: P1-CAT-008 Accumulating
- **WHEN** a cumulative metric takes a distinct count, a simple metric over a distinct count, or a calculated metric as its input, and one takes a simple metric over an additive measure
- **THEN** the first three are reported and the last is not, and a view that merely takes a non-additive measure in is not
#### Scenario: P1-CAT-009 Scope
- **WHEN** a scope names a value the dimension does not list, a dimension the view has no field for, a dimension that does not exist, and values of a dimension that does not list any
- **THEN** the first three are reported and the last is not

### Requirement: Several implementations and metric names
One business metric SHALL have at most one primary implementation. Two implementations of one business metric whose coverage can hold the same data SHALL differ in priority; coverage cannot when the periods do not meet or a dimension both state keeps them apart, and a deprecated implementation is not compared. Two business metrics SHALL NOT share a name or synonym, compared without case.
#### Scenario: P1-CAT-010 Implementations
- **WHEN** a second implementation is made primary with the priority of the first, and when two of equal priority are apart in time, touch in time, are apart in scope, or one is deprecated
- **THEN** the second primary and the equal priority are reported, also where the periods touch, and not where they are apart or one is deprecated
#### Scenario: P1-CAT-011 Names of business metrics
- **WHEN** a metric takes another's name in other case and spacing, and one lists another's synonym and its own name as synonyms
- **THEN** the two clashes are reported at the name and the synonym, and a metric repeating its own name is not
