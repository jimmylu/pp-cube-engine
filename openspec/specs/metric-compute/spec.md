# metric-compute Specification

## Purpose
Compute a query by business metric on one release: plan it, compile it with the kernel, execute it on the engine of the implementation that answers, and return rows named by what was asked together with what they rest on, so that a number can always be traced to a definition, an implementation and a release.

## Requirements

### Requirement: A release to compute on
A release SHALL be opened by business line and version, taken only as names a release can have, so that neither is a path. It SHALL be refused when it is not there or has no model manifest, when its binding file is not the one its record names by digest, and when its model, assembled, has another digest than its record and manifest state. A refusal SHALL NOT repeat the storage's own words.
#### Scenario: P2-COMP-001 Opening a release
- **WHEN** a published release is opened; and then with a business line or a version that is a path, empty, hidden or not a name; a version that is not there, the release without its manifest, with a changed binding file, a changed model file, a changed manifest, a model file that is not a model, and without its record
- **THEN** the first has the digests its record states, its metrics and its model; a name that is not one is refused before anything is read; and each of the others is refused, saying which part is not what the record names

### Requirement: An answer and its basis
Computing a query SHALL plan it, compile the plan with the kernel for the engine of the implementation's data source, and execute that statement and no other. The answer SHALL name its columns by dimension and business metric, give a time in one form and the metric as a number, and carry its basis: the release with its digests, the metric, the implementation, every implementation considered, the query, the Cube query, and the statement by fingerprint and digest.
#### Scenario: P2-COMP-002 The same answer from two engines
- **WHEN** a metric is asked by a dimension and by month with a filter, and the engine answers as Presto does, with columns in its own order, a time with a space and a decimal as text, and as Druid does, with an instant
- **THEN** both answers have the same columns by id and the same rows; one statement went to the implementation's data source with the filter's value as a parameter; the basis names the engine, the release and the implementation and equals its golden; and a limit is the most rows asked of the engine

### Requirement: Failures by step
A query that is refused SHALL reach no engine and be passed on as the refusal. A data source without a connection, a plan the kernel does not compile, an engine that gives no rows and rows that are not the statement's answer SHALL each fail as that step. An engine's failure SHALL be its kind, without the engine's text and without SQL.
#### Scenario: P2-COMP-003 What cannot be computed
- **WHEN** a refused query is computed; a data source has no connection; the engine fails in each of its kinds; and the engine returns rows with a column missing, a short row, a time that is not one or a value that is not a number
- **THEN** each fails as its step with words that hold no SQL; nothing is asked of an engine for the first two; and columns named in capitals are still understood

### Requirement: The tool
`ppcube-metric plan` SHALL print the plan of a query on a release without reaching an engine; `ppcube-metric compute` SHALL print the answer. The query SHALL be read from a file or from standard input. A refusal SHALL be printed as a document on the error stream with exit 1, a failure as words with exit 1, and a misuse with the usage and exit 2.
#### Scenario: P2-COMP-004 Plan and compute from the command line
- **WHEN** the tool plans from a file and from standard input, plans a query that is refused and one that is not JSON, names a release or a query file that is not there, computes where no engine answers and where the connection file lacks the data source, and is misused
- **THEN** the two plans are the same document; the refusals are documents with their codes; each failure says what failed and prints no answer; and each misuse exits with 2

### Requirement: Metrics on engines
Computed on Presto and on Druid, a metric SHALL return the values the execution cases expect of the same data, in the same form and order on both.
#### Scenario: P2-COMP-005 Computed on a real engine
- **WHEN** on an engine holding the fixture a metric is asked by a dimension of all time, a ratio over a year, a metric by month with a filter and for the year, a metric shifted in time, and the first again through the tool
- **THEN** the values are those of the execution cases, by the dimension in order; the months are times in one form, in order, and add up to the year; and the tool prints the library's answer
