# Proposal

## Why
A technical metric may say what it is reconciled with: `baseline: { source, tolerance }`. Until now `source` was free text that nothing read, so there was nothing to reconcile with. Reconciliation is the condition of release the design rests on, since no program can show that an implementation computes what the dictionary says. This is the second of the four changes for the data checks approved on 2026-12-04: it gives a baseline a form that can be checked, reviewed and released.

## What Changes
- A sixth kind of asset file, the baseline, in `baselines/`: expected values of one business metric, each for a period and a slice by dimensions, with where they were copied from. It defines nothing and is not projected.
- First tier: its structure, a period that does not end before it starts, one value for a period and a slice.
- Second tier: its business metric and dimensions exist, and a value is one the dimension lists. A technical metric's `baseline.source` is now the id of a baseline: it exists, is of the business metric the technical metric implements, is sliced only by dimensions the view has a field for, and has at least one value within what the implementation covers.
- A release takes `baselines/` like any kind and records each by digest.
- `docs/design/semantic-layer.md` 0.12 and its translation: the baseline in 4.5.

## Non-goals
- Comparing numbers: reconciliation is the next change, with the other data checks.
- A baseline that is a query, or an interface of another system. Decided against by the owner on 2026-12-04: a query would be an implementation nothing has validated.
- Tolerances per row; a tolerance stays with the technical metric that is reconciled.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `semantic-meta-model`: the baseline as a kind of document.
- `semantic-catalogue`: what a baseline and its users must name.

## Impact
`crates/pp-semantic-model` (a kind, its structure and rules, an example; the type of a technical metric's `baseline` key is renamed `BaselineRef`), `crates/pp-semantic-release` (a test's list of kinds, a golden's digests), `docs/design/semantic-layer.md` and its translation, two READMEs. An asset repository whose technical metrics name a baseline in free text has to name a baseline file now. The kernel is not touched; projection is unchanged.
