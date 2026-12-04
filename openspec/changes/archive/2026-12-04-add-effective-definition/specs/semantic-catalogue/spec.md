## ADDED Requirements

### Requirement: Effective definition
The catalogue SHALL expand a technical metric to a calculation on aggregates of datasets, each with its dataset, aggregation, field, conditions, shifts in time and window, and SHALL state the time the metric is counted by. An aggregate's conditions SHALL be those its measure carries and those every input on the way to it states. A metric built on another SHALL expand to that metric's aggregates. A metric with a name that does not resolve SHALL have no expansion.
#### Scenario: P1-CAT-013 Expansion
- **WHEN** each kind of example metric is expanded, one metric is written with its filter on the input and again on a measure that carries it, a filter and a shift are stated on an input that is a metric, and a metric's view, input, filter member or time does not resolve
- **THEN** each expansion reads as expected, the two ways of writing are equal, what is stated on an input holds for the aggregates under it, and what does not resolve has no expansion while the check reports it

### Requirement: Dimensions are what is compared
In an effective definition a condition and the time SHALL be stated by the dimension the field stands for in the view, and by the dataset and the field where it stands for none, so that fields of two datasets that stand for one dimension are the same subject.
#### Scenario: P1-CAT-015 Another dataset
- **WHEN** an alternative is on a view over another dataset whose fields stand for the same dimensions, with the same filter on both sides, with a filter on one side only, and counted by a field that stands for no shared dimension
- **THEN** the only difference is of source and needs no statement, a statement there is refused, the filter on one side and the other time are differences of logic to be stated, and the message names only those

### Requirement: Differences from the primary implementation
The catalogue SHALL give, for an alternative implementation, its differences from the primary implementation of its business metric, each of a kind: expression, measure, filter, offset, window, time, or source. A difference of source, an aggregate of another dataset, SHALL be one of place, and every other kind one of logic.
#### Scenario: P1-CAT-014 Comparison within one view
- **WHEN** an alternative narrows the denominator and says so, omits saying so, says so without a difference, equals the primary in everything, equals it but for its profile or coverage, differs in a filter, a measure, a shift, the time or the shape of the calculation, and when no implementation is primary
- **THEN** the stated difference is the one computed and accepted; the unstated one, the needless statement, the duplicate and the missing primary are each reported; another profile or coverage is reason enough; and each kind of difference is recognized

### Requirement: Rules on what implementations compute
The check of a catalogue SHALL report: several implementations of one business metric that are not deprecated and none of them primary; an alternative with the effective definition, the profile and the coverage of the primary, as a duplicate; an alternative with a difference of logic and no stated deviation, naming the differences; and a stated deviation where no difference of logic is computed.
#### Scenario: P1-CAT-016 Each rule alone
- **WHEN** the example alternative loses its statement, its difference, and both together with its own coverage, and the primary of a metric with two implementations is made an alternative
- **THEN** exactly one finding is reported each time: an undeclared difference with its text, no difference, a duplicate, and no primary naming both implementations
