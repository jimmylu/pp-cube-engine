## ADDED Requirements

### Requirement: A release with the report of its data checks
A release MAY be given the report of the data checks. The report SHALL be refused unless it names the digest of exactly the asset files released. It SHALL be kept as given, and the record SHALL state its digest, its period, the checks passed, failed and not run, and whether they were required; without a report, that there is none. When required, a release SHALL be refused unless every check of a report ran and passed.
#### Scenario: P1-REL-007 Reports and releases
- **WHEN** a release is built without a report, with one in which all passed, with one that has a failure and a check not run, each required and not; with a report of other asset files; with what is not a report or states counts that are not those of its checks; and with a report as the data checks write it
- **THEN** the record says there is none, or what the report found, and the report is kept byte for byte with nothing else of the release changed; a failure is recorded when not required and refused when required, as are no report and a report without checks; a report of other files is refused either way with both digests; and what is not a report is refused without its text

### Requirement: The release tool and the report
`ppcube-release release` SHALL take the report as a file with `--checks` and SHALL require it with `--require-checks`. The line it prints SHALL say how the checks ended, or that there were none. A refusal SHALL write nothing and exit with 1. `ppcube-release check` SHALL take neither option.
#### Scenario: P1-REL-008 The tool with a report
- **WHEN** the tool releases with checks required and no report, a report that cannot be read, and one with a failure; then with a report in which all passed; then without requiring, with a failure and with no report; then after an asset changed; and is called with the options repeated, without a value, or for `check`
- **THEN** the first three exit with 1 and write nothing; the release with the passing report is offered by the service and holds the report; the next two are made and say the counts and that there were none; the stale report is refused; and each misuse exits with 2
