# Proposal

## Why
The semantic layer design gave a technical metric one line: "measures of type `number`, and views". It did not say what a technical metric is as a definition, how it refers to measures, how it relates to a view, how the formula of a business metric is written, or where the mapping between the two kinds of metric is kept. The owner asked, and decided on 2026-12-01 that a technical metric is defined on views, by the measures and dimensions a view offers.

## What Changes
- `docs/design/semantic-layer.md` becomes version 0.2:
  - a fifth kind of asset, the analysis view, between the logical dataset and the business metric;
  - 4.1, the formula of a business metric: named terms, a closed grammar, arithmetic on aggregated terms;
  - 4.2, the technical metric: bindings of terms by name, with the checks that make a binding valid;
  - 4.3, the projection: a generated `number` measure in the view's root cube, with what the kernel was asked and answered;
  - 4.4, the mapping between business and technical metrics: one authoritative field, an index, a binding file in the snapshot;
  - the chain, validation, release, service, storage, the order of work, two decisions and two open questions follow.
- `docs/design/engine-kernel.md`: one sentence, that the projection uses the contract as it is.

## Non-goals
- No behaviour changes and no code. The projection is built in phase P1.
- The kernel's contract is not widened. Whether the baseline should admit a join from a dimension's dataset to a fact is recorded as open.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
None. This change states no requirement: it records design.

## Impact
`docs/design/semantic-layer.md`, one sentence in `docs/design/engine-kernel.md`. No SQL output changes; no golden changes.
