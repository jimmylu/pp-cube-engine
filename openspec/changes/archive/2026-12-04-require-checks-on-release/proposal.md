# Proposal

## Why
The data checks write a report, and nothing reads it. A release is made from asset files whether or not anything asked the data, and afterwards nobody can tell which it was. The design makes reconciliation the condition of release. This is the last of the four changes for the data checks approved on 2026-12-04; the owner chose that a release records the report and requires it by a switch.

## What Changes
- `ppcube-release release` takes `--checks <report>` and `--require-checks`; the library has `build_checked` with `Checks { report, required }`. `build` is as before.
- A report has to be of the asset files that are released, by the digest it names; one of other files is refused, required or not.
- The report is kept as `releases/<version>/checks.json`, as given. `release.json` gains `checks`: the report's digest, its days, the counts of checks passed, failed and not run, and whether they were required; `null` without a report. The golden of the record changes by that one line.
- Required: there is a report and every check ran and passed.
- `docs/design/semantic-layer.md` 0.14 and its translation: 8.2.

## Non-goals
- Running the checks from the release tool: it reaches no engine.
- Requiring by default. That waits for the change unit and approval, which decide who may release what.
- A report that cannot be forged. Whoever writes the assets can write a report; this controls a procedure.
- Reading what each check found. A release reads the outcomes.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `semantic-release`: a release with the report of its data checks.

## Impact
`crates/pp-semantic-release` (library, tool, README, one golden line), one test in `crates/pp-semantic-check`, the design and its translation, the check crate's README. `pp-semantic-release` does not depend on `pp-semantic-check`: it reads the report as a document. A reader of `release.json` meets a new key.
