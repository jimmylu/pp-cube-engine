# statement-execution Specification

## Purpose
Run one statement the kernel compiled on an engine and return its rows, so that data checks and, later, the metric service execute through one place that sends nothing but compiled statements and leaks nothing in its failures.

## Requirements

### Requirement: Connections without secrets
A connection file SHALL name, for each data source, an engine (presto, druid or doris), the engine's origin and an account, and MAY name the environment variable or the file that holds the account's secret. A secret written in the file SHALL be refused and not repeated. A URL SHALL be an origin without a user, a path or a query. A secret SHALL be accepted only for `https`, or for this host as told by its parsed address. A connection SHALL NOT show its secret.
#### Scenario: P1-RUN-001 A connection file
- **WHEN** a file with a Presto, a Druid and a Doris data source is read, and then with a secret written in it, both places for a secret, a variable that is not set, a file that cannot be read, an unknown key or engine, a URL with a user, a path, a query or another scheme, a secret over plain http to another host, and a host whose name only begins like this one's
- **THEN** the connections are as the file says, with the secret from its place and shown only as set; and each fault is refused with the data source and the key, without any secret in the message

### Requirement: Presto by its statement protocol
A statement SHALL be posted to Presto with its SQL unchanged, and its pages followed to the last. With parameters, the SQL SHALL travel as a prepared statement with its placeholders, and only typed literals SHALL be written into what is executed. Session properties SHALL be sent as the session header, and the account, catalog and schema as theirs; a secret SHALL go with every request.
#### Scenario: P1-RUN-002 A statement on Presto
- **WHEN** a statement without parameters is answered in three pages, and one with text holding a quote, numbers, a boolean and a null is executed with a secret
- **THEN** the rows of all pages are returned under the columns' names; the first body is the SQL itself; the prepared statement decodes to the SQL byte for byte and the executed text holds only the literals; and every request carries the credential

### Requirement: Failures are kinds
A failure SHALL be one of: unreachable, timeout, an HTTP status, a refusal by the engine with at most the engine's own category name, an answer that is not the protocol's, an answer larger than allowed, a parameter that cannot be given, or an engine that is not executed on. No failure SHALL carry what the engine wrote, SQL, a parameter's value or a credential. A row more than `max_rows` SHALL be a failure, and a Presto statement that ends early SHALL be told to stop.
#### Scenario: P1-RUN-003 Presto failures
- **WHEN** Presto answers with an error, with a next page on another origin or on one that only begins alike, busy and then well, with status 500, with more rows than allowed, with what is not the protocol's, too late and not at all, and when a value cannot be written
- **THEN** each is its kind without the engine's message; the foreign page is not asked for; busy is asked again; the statement with too many rows is cancelled; and an unwritable value is refused before anything is sent

### Requirement: Druid by its SQL endpoint
A statement SHALL be posted to Druid's SQL endpoint with its SQL unchanged as the query, its parameters as a typed list beside it, and its session properties as the query's context. The first row of the answer SHALL be the columns' names.
#### Scenario: P1-RUN-004 A statement on Druid
- **WHEN** a statement with every kind of parameter and a session property is executed with a secret, one returns no rows, and Druid answers with status 400, with what is not a list of rows, with more rows than allowed, or too late
- **THEN** the body holds the query, the typed parameters and the context, and the rows are returned under the header's names; no rows is an empty result; and each failure is its kind without the engine's message

### Requirement: An engine that is not executed on
For a connection to an engine this capability does not execute on, execution SHALL fail naming the engine and SHALL send nothing.
#### Scenario: P1-RUN-005 Doris
- **WHEN** a statement is executed on a Doris connection
- **THEN** the failure names Doris and the engine receives no request

### Requirement: What the kernel compiled runs
A statement the kernel compiled for the connection's dialect, with a filter as its parameter, SHALL run on Presto 0.296 and on Druid 26.0 and return the columns the compile result names.
#### Scenario: P1-RUN-006 On running engines
- **WHEN** a count by a dimension with a filter is compiled by the kernel for each dialect and executed on a running Presto and a running Druid, with every kind of value as a parameter, with a row limit one below the result, and with a statement the engine refuses
- **THEN** the rows come back under the compiled aliases, the values arrive as what they are, one row too many is a failure, and the refusal is the engine's category on Presto and a status on Druid
