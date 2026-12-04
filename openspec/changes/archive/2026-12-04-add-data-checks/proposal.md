# Proposal

## Why
The first two tiers of validation read asset files. Whether a grain identifies a row, a join reaches one row, or a metric returns what finance wrote down is a matter of the data, and nothing asked the data. An implementation on another dataset is told apart from the primary only by reconciliation, which did not exist; a baseline was a file nothing compared with. This is the third of the four changes for the data checks approved on 2026-12-04.

## What Changes
- A crate `pp-semantic-check` and a tool `ppcube-check` with `plan` and `run`.
- Five kinds of check: a dry run of every technical metric; the grain of every dataset; the key of a join in its target; a technical metric against the rows of its baseline; an alternative implementation against the primary one, by month.
- Every check is a Cube query on the projected model, compiled by the kernel; a count of rows is added to a copy of the model.
- A report: the digest of the checked assets, the days, each check with its outcome and what was found.
- `pp-semantic-release` offers the catalogue of asset files and the digest of asset files, which it had inside `build`.
- The designs: `semantic-layer.md` 0.13 (5.4 as built), `engine-kernel.md` 0.9 (an eleventh crate), and their translations.

## Non-goals
- A release that requires a report: the next change.
- Doris: nothing executes on it yet; a check on a Doris data source is reported as not run.
- Checks by the caller's identity, schedules and alerts, profiles of values (nulls, completeness of dimension values).
- Running the engine tests in the remote engine tiers: a harness change of its own.

## Capabilities
### New Capabilities
- `data-checks`: what is asked of an engine about assets, and how the answers are reported.
### Modified Capabilities
None.

## Impact
New `crates/pp-semantic-check`. `crates/pp-semantic-release` exports two functions; `build` is unchanged in what it returns. `crates/pp-semantic-model`: `Period` can be written out. Two designs and their translations, the top README. The kernel, projection and released models are not touched.
