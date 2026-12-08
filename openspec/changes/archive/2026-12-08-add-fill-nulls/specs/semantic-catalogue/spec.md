## MODIFIED Requirements

### Requirement: Differences from the primary implementation
The catalogue SHALL give, for an alternative implementation, its differences from the primary implementation of its business metric, each of a kind: expression, measure, filter, offset, window, fill, time, or source. A difference of source, an aggregate of another dataset, SHALL be one of place, and every other kind one of logic.
#### Scenario: P1-CAT-014 Comparison within one view
- **WHEN** an alternative narrows the denominator and says so, omits saying so, says so without a difference, equals the primary in everything, equals it but for its profile or coverage, differs in a filter, a measure, a shift, the time or the shape of the calculation, and when no implementation is primary
- **THEN** the stated difference is the one computed and accepted; the unstated one, the needless statement, the duplicate and the missing primary are each reported; another profile or coverage is reason enough; and each kind of difference is recognized

## ADDED Requirements

### Requirement: Counting as zero is part of what is computed
The effective definition SHALL say of an input that counts as zero that it does, around what the input expands to, and of no other input. That one implementation counts an input as zero and the primary does not, or the reverse, SHALL be a difference of kind fill, a difference of logic, given once with what is counted compared as it would be without it.
#### Scenario: P1-CAT-018 In the definition, and as a difference
- **WHEN** a derived metric and a ratio count an input as zero; the same calculation without it is an alternative, with its deviation stated and without; an alternative counts as zero where the primary does not; and a metric is built on one that counts as zero
- **THEN** the definitions say `or 0` at that input only, each alternative has the one difference of fill, the unstated one is refused, and the metric built on it keeps the zero where it was
