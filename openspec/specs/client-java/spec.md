# client-java Specification

## Purpose
Define the Java client of the compile service and the runnable example that uses it.

## Requirements

### Requirement: Java client from the contract
The repository SHALL hold a Java client whose stubs are generated from the service's contract in the same checkout and which carries the kernel's version. Its packages SHALL be named after the contract's package and each source file SHALL sit where its package says. It SHALL give a compiled query with its ordered typed parameters, session properties, columns and fingerprint, bind parameters by type, report an answer without SQL as a refusal of its kind, and refuse to send a token unencrypted.
#### Scenario: B1-CLIENT-002 The client and the example follow the repository
- **WHEN** the client's build, the example's build, their Java sources and the example's service arguments are read
- **THEN** the client is generated from the service's contract, both carry the kernel's version, every Java file's package begins with `dev.ppcube.` and equals its directory, the contract names `dev.ppcube.engine.v1` as its Java package, and the example's service takes the arguments of the shipped deployment but for how often it reads its store

### Requirement: Runnable example
The repository SHALL hold an example that runs: a model store in the published layout, the service as deployed, a warehouse, and a Java back end that compiles each user's questions under their row-level rules, executes the SQL with bound parameters and session properties, and checks the rows. Its model SHALL be the property-insurance scenario's and its expected answers those of the executed cases.
#### Scenario: B1-CLIENT-001 The example asks the scenario
- **WHEN** the example's store is assembled and each of its questions is compiled for its user's rules
- **THEN** the model equals the scenario's, fifteen questions compile with the stated columns, two are refused with the stated kind, and where a question is an executed case its query and expected rows are that case's, under the security case's rule for the restricted user

### Requirement: Java client of the metric service
The Java client artifact SHALL hold a client of the metric service, generated from that service's contract in the same checkout beside the compile service's. It SHALL give an answer as columns by id and kind, rows of plain values and the basis; report a refusal with its code, its place and the considered implementations, and a failure with its step, each as its own exception and apart from a failed call; read a code or a kind it does not know as unknown; and refuse to send a token unencrypted.
#### Scenario: P2-CLIENT-001 The client follows the metric contract
- **WHEN** the client's build, the metric service's contract and the client's source are read
- **THEN** the build generates from the contract of the checkout without removing the compile service's stubs, the contract names `dev.ppcube.metric.v1` as its Java package, every refusal code and failure kind of the contract has its case in the client, every call of the contract is made, and a token over plaintext is refused

### Requirement: Runnable example of the metric client
The example SHALL hold a business line's semantic assets and their release as the release tool writes it, run the metric service from the same image with the arguments of the shipped deployment and a connection to the example's warehouse, and have its Java back end ask questions by business metric through the client, check each answer and each refusal against what the example states, and show the basis of an answer.
#### Scenario: P2-CLIENT-002 The example's metrics follow the repository
- **WHEN** the example's store, its questions by business metric, its services and its connection file are read
- **THEN** the assets of the line are those of the execution cases; the release in the store is byte for byte what a release of them writes, with nothing beside it; each question is planned by the implementation and with the columns the example expects, or refused with the code, place and reason it expects; two expected answers are those of executed cases; the metric service takes the arguments of the shipped deployment as the image's other binary; and its connection file holds no secret
