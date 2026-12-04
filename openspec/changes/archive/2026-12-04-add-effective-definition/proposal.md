# Proposal

## Why
One business metric may have several technical metrics. The design's rules for them rest on knowing what each computes, whatever way it is written: a filter may be on an input or inside a measure, and a metric may be built on another metric. Until that is computed, two implementations with different meanings pass every check, which is the one failure the dictionary of business metrics exists to prevent.

## What Changes
- `pp-semantic-model`:
  - `Catalogue::effective_definition`: a technical metric expanded to the aggregates of datasets, with their filters, shifts and windows, and the time it is counted by. Filters and time are stated by the dimension a field stands for.
  - `Catalogue::differences`: an alternative implementation against the primary one, as a list of differences of seven kinds. A difference of `source`, another dataset, is one of place; the others are differences of logic.
  - Rules of the catalogue: several implementations and no primary; a duplicate; a difference of logic that is not stated; a stated deviation where none is computed.
  - A technical metric gains the optional key `deviation`, the difference in its author's words. The primary has none.
- `pp-semantic-projection`: the binding file carries, for each implementation, the effective definition as text, the computed differences and the deviation.
- An example implementation that differs from its primary and says so.
- `docs/design/semantic-layer.md` 0.10 and its translation: 4.5 as built.

## Non-goals
- Reconciliation, the rule of tier 3 that shows two implementations return the same numbers.
- Deciding that two aggregates of different datasets are the same quantity.
- Normalizing arithmetic: `a + b` and `b + a` are compared as written.
- A reviewer's confirmation as a recorded act; that comes with change units.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `semantic-catalogue`: effective definitions, differences, and the rules on them.
- `semantic-meta-model`: the key `deviation`.
- `semantic-projection`: the binding file's content.

## Impact
`crates/pp-semantic-model` (a new module, rules, one key, one example), `crates/pp-semantic-projection` (the binding file; its golden gains fields), `crates/pp-semantic-release` (a golden's digests), `docs/design/semantic-layer.md` and its translation, the model crate's README. Phase P1. The kernel is not touched; no SQL of an existing metric changes.
