# metric-service Specification

## Purpose
Offer queries by business metric to callers in other processes: a gRPC service of its own, beside the compile service and not inside it, that computes on a named release and returns an answer with its basis, a refusal the caller can act on, or the step that failed, and that protects its listener, bounds its work and logs no query.

## Requirements

### Requirement: Compute over gRPC
`Compute` SHALL take a release, by business line and version, and a query by business metric as JSON, and answer with columns named by the id of a dimension or of the business metric with their kind, rows of typed cells, and the basis as JSON. A decimal an engine wrote as text SHALL be a number, a time SHALL be in one form, and a value there is none of SHALL be null.
#### Scenario: P2-SVC-001 An answer
- **WHEN** a metric is asked by a dimension and the engine answers with a decimal as text and a row without values, and a metric is asked by month
- **THEN** the columns are the dimension and the metric by id and kind, the cells are text, numbers and nulls, the basis names the release, the implementation and the engine and holds the query, one statement went to the implementation's data source, and the time is a column of its kind in one form

### Requirement: A refusal and a failure are results
A query that cannot be answered SHALL be a refusal with a code from a closed set, the place in the query and, where no implementation fits, every implementation with its reasons. A step that failed SHALL be a failure with the step as its kind: the release, no connection, compile, execute, answer. Neither SHALL be a gRPC error, and a failure SHALL carry no SQL and nothing an engine wrote. A request without a release SHALL be an invalid argument.
#### Scenario: P2-SVC-002 Refused, or failed
- **WHEN** queries are asked that are not JSON, name a metric, a dimension or an implementation the release does not have, group by a time dimension, or fit no implementation; and a query is computed on a release that is not there, on a version that is a path, with an engine that fails in three kinds, with rows that are not the answer, and without a connection; and a request has no release
- **THEN** each of the first is a refusal with its code and place and no engine is asked; each of the second is a failure of its step, a path being a release that is not there; and the last is an invalid argument

### Requirement: Check and the definitions
`Check` SHALL answer with the plan of a query as JSON, or the refusal, and SHALL reach no engine. `ListMetrics` SHALL give the business metrics of a release by id, each with its implementations in the order they are tried. `GetMetric` SHALL give one business metric with each implementation's profile, coverage, dimensions and definition, and refuse a metric the release does not have.
#### Scenario: P2-SVC-003 Without an engine
- **WHEN** a query is checked that can be answered, one that cannot, and one on a release that is not there; the metrics of a release are listed; and a metric it has and one it does not have are asked for
- **THEN** the plan names the implementation, the Cube query and the columns; the refusal and the failure are as for computing; the list is in order with each metric's implementations; the metric carries what its implementation computes; and no engine was asked

### Requirement: A token, a bound and a log
Where a token is set every call SHALL need it as a bearer token, and one without it SHALL be unauthenticated. No more queries SHALL be computed at once than the host allows; one more SHALL be refused at once as resource exhausted, while calls that need no engine are answered. An admitted request SHALL be logged as one line with the call, the release, the outcome and the time, without the query, and with what the caller wrote only where it is a plain name.
#### Scenario: P2-SVC-004 Admitted, bounded, logged
- **WHEN** calls come without a token, with a wrong one, with the token outside the bearer form and with it; three admitted calls are logged, one with a request id that has a line break; and a second query is computed while the first waits for its engine
- **THEN** only the call with the bearer token is answered; the log has one line for each admitted call with its outcome, no query and an empty id for the one with the line break; and the second query is refused at once, a check is still answered, and a query is admitted when the first has finished

### Requirement: Releases opened once
A release SHALL be opened when first asked for and kept; asked for again it SHALL not be read again. No more SHALL be kept than a number, the one opened first making room. A release that cannot be opened SHALL NOT be kept, and SHALL be found once it is complete.
#### Scenario: P2-SVC-005 Kept and making room
- **WHEN** a release is asked for twice with its files removed in between, two more are asked for where two are kept, the first is asked for again, and a version is asked for before and after it is released
- **THEN** the second answer is the first, without a read; the first has made room and, read again, is not there; and the version is refused before its release and found after

### Requirement: The process
The service SHALL print its address when it listens, answer the standard health check for the whole server and for its own name, and serve its calls over the network. It SHALL refuse to start beyond loopback without a certificate, a key and a token, without its repository, its connection file or its address, and with a connection file that holds a secret, which it SHALL NOT repeat.
#### Scenario: P2-SVC-006 Started and asked over the network
- **WHEN** the process is started on loopback with an engine nothing listens on and is asked for its health, a check, a computation and the metrics; is started with a token and asked without and with it; and is started beyond loopback without TLS or a token, without each thing it needs, and with a secret in its connection file
- **THEN** it is serving, the check is a plan, the computation is a failure of execution that says the engine could not be reached, the metrics are listed; the token is asked for; and each start that should not happen exits with 2 and the usage, the secret not among its words

### Requirement: The service on engines
Started against Presto and against Druid, the service SHALL compute over the network the values the execution cases expect of the same data.
#### Scenario: P2-SVC-007 Asked over the network, computed on a real engine
- **WHEN** the process is started against an engine holding the fixture and a metric is asked by a dimension
- **THEN** the rows are those of the execution case, in the dimension's order, as typed cells, and the basis names the implementation

### Requirement: A metrics endpoint
With a metrics address the service SHALL answer `GET /metrics` in the Prometheus text format and no other path: calls by the call and how they ended, a call that was not admitted among them; the queries being computed and their limit; the releases kept open; and the version. No release, metric, query or credential SHALL be a label or a value.
#### Scenario: P2-SVC-008 What the metrics say
- **WHEN** the service is scraped before any call, then after a call without a token, two checks, a check that is refused and a computation whose engine cannot be reached, and other paths are asked
- **THEN** the first scrape has the limit, no computation, no release open and the version, and no call; the second counts each call by its outcome, with one release open; nothing a caller wrote is in it; and the other paths are not found

### Requirement: The shipped deployment
The repository SHALL hold a manifest that deploys the metric service as three replicas, replaced one at a time and never fewer than two, from the compile service's image and version with the metric service as its command, with a secret of its own that the compile service's manifest does not name. Its arguments SHALL start the service; its probe SHALL ask the metrics port; its connection file SHALL hold no secret; and the engine's timeout, the drain and the grace period SHALL be in that order.
#### Scenario: P2-SVC-009 Started from the manifest
- **WHEN** the manifest is read, and the service is started with exactly its arguments, only paths and ports changed, with its connection file, a certificate and a token, then probed, asked over TLS without and with the token, and sent the signal an orchestrator sends while a client holds its connection
- **THEN** the manifest states its replicas, its image as the compile service's, its command as a binary the image holds, and its own secret; the timeout, the drain and the grace period are in order; the service starts, answers the probe, asks for the token over TLS and serves with it; and on the signal it exits cleanly and promptly
