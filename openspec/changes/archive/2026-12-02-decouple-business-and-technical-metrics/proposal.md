# Proposal

## Why
Version 0.2 of the semantic layer design put a structured formula in the business metric, over named terms, and let a technical metric only bind those terms. The owner judged that, and a classification of business metrics into atomic, derived and composite, too heavy for the business owners who maintain them, and decided on 2026-12-02: a business metric is a dictionary entry in words; a technical metric is configured on the measures of a view and holds the expression, the filters and the shifts in time; the two are decoupled; the implementations of one business metric show their differences explicitly.

## What Changes
`docs/design/semantic-layer.md` becomes version 0.3:

- 1.4, what consistency is promised, and for which numbers.
- 4.1, the business metric as a dictionary entry, and what that gives up.
- 4.2, the technical metric: four types, an expression over inputs, structured filters, an offset in time, a cumulative window; its vocabulary set beside dbt's metric specification, with what is the same and what differs.
- 4.3, the projection of each of those to the Cube model, and two questions not yet asked of the kernel.
- 4.5, several implementations of one business metric: a declared profile, a computed effective definition, and the rules.
- Validation, the service, the order of work, decisions 10 to 12 and one open question follow. Decision 9 is marked as replaced.

## Non-goals
- No behaviour changes and no code.
- No compatibility with dbt. Its vocabulary is used; its files are not read.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
None. This change states no requirement: it records design.

## Impact
`docs/design/semantic-layer.md`. No SQL output changes; no golden changes.
