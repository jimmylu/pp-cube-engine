# data-checks Specification

## Purpose
Ask an engine what asset files claim about the data, with queries the kernel compiled: that grains and join keys identify rows, that a metric returns what its baseline holds, and that implementations of one business metric agree. The report is what a release can later require.

## Requirements

### Requirement: A plan of checks
For a catalogue and a period, the plan SHALL hold a dry run of every technical metric, a check of every dataset's grain, a check of a join's key on the side that has to be unique, where that key is not that side's grain, a check for every baseline row a technical metric covers, and a comparison of every alternative implementation with the primary. Each SHALL be a Cube query on the projected model; planning reaches no engine.
#### Scenario: P1-CHK-001 The plan of the example assets
- **WHEN** the checks of the example assets, with a baseline and an alternative implementation, are planned for a period
- **THEN** the plan is the recorded one: each check with its id, what it claims, its data source and its Cube query; the model the queries are for counts rows in every cube; and every query compiles for Presto, Doris and Druid
#### Scenario: P1-CHK-002 The plan follows the assets
- **WHEN** a join goes to a key that is not its target's grain, a join is one to one, a join is one to many, an alternative shares no day or no value with the primary, shares some, or is approximate, the assets do not hold together, and a dataset has a field named like the count of rows
- **THEN** the join's key is checked over the whole target, from both ends when one to one, and on the side the join starts from when one to many; the comparison is planned over what both cover, with the alternative's tolerance, or is in the plan as not to be asked, with the reason; and faulty assets have findings and no plan
#### Scenario: P1-CHK-007 The key of a one-to-many join
- **WHEN** a dataset joins another one to many by a key that is not the grain of the dataset that declares the join
- **THEN** the plan holds one join-key check, on the dataset that declares the join, asking whether that key identifies one of its rows, and none on the dataset it joins

### Requirement: Judging answers
A dry run SHALL pass when the engine answers. A key check SHALL pass when no row comes back, and otherwise say the key and how often it occurs. A baseline check SHALL pass when the value is within the tolerance as a fraction of the expected value, an expected zero expecting zero. A comparison SHALL pass when both implementations have the same months and each month agrees within the tolerance.
#### Scenario: P1-CHK-003 Answers and outcomes
- **WHEN** each kind of check is given answers that meet and that miss what it expects: a repeated key, a value inside, at the edge of and outside the tolerance, no value, a month that differs and a month only one implementation has
- **THEN** the outcome is passed or failed accordingly, and a failure says what was found

### Requirement: The report
A report SHALL hold the digest of the asset files that were checked, the period, the counts of checks passed, failed and not run, and each check with its outcome and what was found. A check that could not be asked SHALL be not run, with the reason and without text of the engine. A report SHALL pass only when it has checks and all passed. The digest SHALL depend on the paths and texts of the files and not on their order.
#### Scenario: P1-CHK-004 A run and its report
- **WHEN** a plan is run against answers of which one repeats a key and one data source cannot be reached
- **THEN** the report counts one failed and one not run, names the key and the kind of failure, does not pass, and carries the digest of the files; the digest changes with a file's text and not with the order; and a report without checks does not pass

### Requirement: The tool
`ppcube-check plan` SHALL print the checks of a business line's assets without reaching an engine. `ppcube-check run` SHALL ask them on the engines of a connection file, write the report, and exit with 0 only when every check ran and passed. Assets with faults SHALL be told with their files and nothing asked.
#### Scenario: P1-CHK-005 The tool
- **WHEN** the tool plans, then runs where no engine answers, where the connection file lacks the data source, where the engine is one nothing executes on, and on assets with a fault
- **THEN** the plan is printed and the exit is 0; each run exits with 1 with every check in the written report as not run and the reason; and the faulty assets are told with their file

### Requirement: Checks on engines
The checks SHALL be executed on Presto and Druid through statements the kernel compiled. On data that is as the assets say every check SHALL pass, and a fault in the data or in an asset SHALL fail the check that is of it.
#### Scenario: P1-CHK-006 The checks on a real engine
- **WHEN** the checks of the example assets run on a Presto and on a Druid holding the fixture, and then with a grain that does not identify a row, a join to a key that repeats, a baseline value that is off, and an alternative that filters what the primary does not
- **THEN** all pass at first, and each fault fails its own check, which says what it found
