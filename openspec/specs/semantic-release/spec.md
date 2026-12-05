# semantic-release Specification

## Purpose
Write the asset files of a business line, checked and projected, as a model version the compile service offers, with a record of what was released, so that a definition reaches the service by a repeatable act and never by hand.

## Requirements

### Requirement: A release is a function of the asset files
Building a release SHALL take a version and the asset files of one business line and give, without reading or writing anything: the projected Cube model as one file a cube or view with a manifest that states the model's digest; a release record naming each asset by kind, id, version and digest, and the model and the binding file by digest; the binding file; and each asset file as it was. The same files SHALL give the same release whatever their order.
#### Scenario: P1-REL-001 The files of a release
- **WHEN** a release is built from the example assets, in their order and in reverse
- **THEN** the two are equal; the model's files assemble to a model whose digest is the one the manifest and the record state; every asset is kept as it was and recorded by its digest; and another version of the same assets has the same model digest

### Requirement: The compile service offers a published release
A published release SHALL be a model version the compile service's store loads as `<business line>/<version>`, with the digest the release states, without a change to the service and without the service rejecting what lies beside `models`. The service SHALL compile the release's technical metrics.
#### Scenario: P1-REL-002 Published and offered
- **WHEN** the assets of a business line are read, built and published, the service scans the same directory, and a second version is published
- **THEN** the service offers each version with the release's digest and rejects nothing, and compiles a metric of the release with its filter and the dataset's mandatory filter in the SQL

### Requirement: A version is written once
Publishing SHALL refuse a version of which any file is already in the repository, under `releases` or under `models`, and SHALL then write nothing and change nothing.
#### Scenario: P1-REL-003 Publishing again
- **WHEN** a published version is published again with the same and with other content, and a version is published where a file of either part is left over
- **THEN** each is refused as existing, and the repository holds exactly what it held

### Requirement: Complete or not offered
Publishing SHALL write what was released first, the model after it and the model's manifest last. A release interrupted before its manifest SHALL NOT be offered by the compile service, and its version SHALL stay taken. A failure of storage SHALL be reported without the storage's own text.
#### Scenario: P1-REL-004 Order and interruption
- **WHEN** a release is published through a repository that records what is created, and through one that fails in the middle of the model
- **THEN** the record is written before the model and the manifest last; after the failure there are model files and no manifest, the service offers nothing, and publishing the version again is refused

### Requirement: Refusal with the place
A release SHALL be refused, with nothing written: for a version or a business line that is not a name the store accepts; for a file under `assets` that is not `<kind>/<id>.yaml` or when there is none; for a file that is not a valid document or is not named after the asset it defines, with every issue and its file; and for assets that do not hold together or cannot be projected, with the findings.
#### Scenario: P1-REL-005 What is refused
- **WHEN** a release is asked for with bad names, files out of place, an invalid document, a document with an unknown key, a misnamed file, and an asset missing that others name
- **THEN** each is refused in its kind, the issues of several files are reported together with their files, and the directory holds what it held

### Requirement: The release tool
`ppcube-release check` SHALL validate and project the assets of a business line and write nothing; `ppcube-release release` SHALL also write the version. Success SHALL print one line and exit with 0; a fault of the assets or the repository SHALL be on the error stream with exit 1; a command that is not understood SHALL print the usage with exit 2.
#### Scenario: P1-REL-006 Check, release and misuse
- **WHEN** the tool checks, releases, releases the same version again, checks assets with a fault, and is called with a missing, unknown or repeated option
- **THEN** the check writes nothing, the release is offered by the service, the second release exits with 1, the fault is named with its file, and each misuse exits with 2 and the usage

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
