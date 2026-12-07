# Proposal

## Why
The semantic layer design had eight questions still open, the second to the ninth of its chapter 11. The owner asked for each to be researched and discussed with a recommendation, and decided them on 2026-12-07.

## What Changes
- `docs/design/semantic-layer.md` 0.23, with its translation: decisions 19 to 26, and each where it belongs.
  - 4.2: an input may count as zero where it has no value; how a technical metric on several views is written.
  - 4.3: how the inputs of such a metric are obtained; a `one_to_many` join, in stages; a filter on a calculated input, pushed down in every case.
  - 4.5: counting as zero is a difference of logic.
  - 5.4: two contracts, one owner, two rules.
  - 8.2: a shared space for dimensions and business metrics. 8.3: the authoring service on the control plane.
  - Chapter 11 has nothing open.
- `docs/design/engine-kernel.md` 0.13, with its translation: 6.9, when the upstream pin moves.

## Non-goals
- Building any of it. What the decisions ask to be built is recorded as issues.

## Decisions of the owner recorded here
Decisions 19 to 26. Three differ from what was recommended: the pin moves when needed, where a measured trial upgrade had been recommended; a filter on a calculated input is pushed down in every case, where ratios and derived metrics only had been recommended; and a `one_to_many` join is admitted, by the owner's rule that what upstream supports and is common should be supported, weighed by its cost.

## Impact
Design documents only.
