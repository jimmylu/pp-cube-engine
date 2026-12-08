# catalogue-service Specification

## Purpose
Offer the assets of a release read-only to callers in other processes: a gRPC service of its own, beside the metric service, that answers with every object of a named release, what the catalogue derives for it, the model generated from it, what refers to what, and the releases of a line, holding each release to its record and logging no definition.

## Requirements

### Requirement: The objects of a release
`ListObjects` SHALL take a release, by business line and version, and optionally one kind of asset, and answer with the assets of that release by kind in the order of the chain and then by id. Each SHALL carry its id, version, name and owner where the asset has them, and what the release generated from it: a cube named after a dataset, a Cube view named after an analysis view, a measure on the view of a technical metric, and nothing for a dimension, a business metric and a baseline.

#### Scenario: P2-CAT-001 The tree of a release
- **WHEN** the objects of a release are listed, all of them and of one kind
- **THEN** the first list holds every asset, dimensions, datasets, analysis views, business metrics, technical metrics and baselines in that order, each kind by id, each with its version, its name and owner where it has them, and what it generates; and the second holds the assets of that kind alone

### Requirement: The page of an object
`GetObject` SHALL take a release, a kind and an id, and answer with the asset's file as released, the same document as JSON, what the catalogue derives for its kind, and the entries of the release's check report whose asset is this object; the entries SHALL be absent when the release kept no report.

#### Scenario: P2-CAT-002 The page of an object
- **WHEN** a dataset, the analysis view, a business metric, a technical metric, a dimension and a baseline of a release are asked for, in a release that kept a report of data checks and in one that kept none
- **THEN** each answer holds the file as released, byte for byte, and its document as JSON; the dataset's holds its fields with the dimension each stands for and the column each reads, its measures with the field each aggregates, its joins and its mandatory filters; the view's holds every member with its path, its dataset and the dimension a field stands for, and the dimensions of the release no field of the view stands for; the business metric's holds its implementations in the order they are tried, with profile, coverage, dimensions, what each computes and in what it differs from the primary; the technical metric's holds its effective definition as text, in what it differs from the primary and the measure it generates; the baseline's holds the technical metrics reconciled with it; the dimension's holds nothing beyond its document; and each holds the report's entries about it, or none where no report was kept

### Requirement: The generated model
`GetGeneratedModel` SHALL take a release and optionally the name of a file, and answer with the digest of the release's model and its files as the release wrote them: every cube and view, and the binding file. Without a name it SHALL list the files with their path, kind and name and no text; with a name it SHALL answer with that one file and its text.

#### Scenario: P2-CAT-003 The files of the model
- **WHEN** the generated model of a release is asked for without a name, and then the name of a cube, of a view and of the binding file are asked for
- **THEN** the first answer holds the model's digest and every file with its path, kind and name and no text; each of the others holds that one file with the text the release wrote; and the cube is named after its dataset, the view after its analysis view

### Requirement: Lineage
`GetLineage` SHALL take a release and optionally a kind and an id, and answer with the references of the release's semantic model: the nodes, which are the six kinds of asset and the tables the datasets read, named by data source and table, and the references among them. When a kind and an id are named it SHALL also answer with what the object refers to, what refers to it, and what it rests on and what rests on it through any number of steps, without the object itself.

#### Scenario: P2-CAT-004 What refers to what
- **WHEN** the lineage of a release is asked for, and then that of a dataset, of a dimension, of a technical metric and of a business metric
- **THEN** the first answer holds every asset and every table its datasets read, and the references: a dataset to the table it reads, to a dimension a field stands for and to a dataset it joins; a view to the datasets it starts at or reaches and to a dimension a field stands for in it; a technical metric to the business metric it implements, to its view, to a technical metric an input is, and to the baseline it is reconciled with; a baseline to its business metric and to a dimension a row is sliced by; a dimension to its parent; and each of the others holds those references of the object, the references to it, and the closures without the object itself

### Requirement: The releases of a line
`ListReleases` SHALL take a business line and answer with its versions whose record and model manifest are both there, ordered by version. Each SHALL carry the digest of the model, the number of assets of each kind in the order of the chain, and, when the record names a report of data checks, how many checks passed, failed and did not run, whether a report was required, and the period the report asked about.

#### Scenario: P2-CAT-005 Which versions exist
- **WHEN** the releases of a line are listed that holds a release with a report of data checks, a release without one, and a release that was interrupted before its model manifest was written; and a line with no release and a name that is not a business line are asked
- **THEN** the first two are listed in order with the model's digest and the count of each kind, the first with its checks and the second without; the interrupted one is not listed; the line with no release is an empty list; and the name that is not a business line is an invalid argument

### Requirement: A release is held to its record
A release SHALL be opened only if its model manifest is there, its record and manifest name the same model, every asset its record lists is there with the digest the record states and loads, its binding file and its model are the ones the record names, and the report of its data checks, when the record names one, is the one the record names. The catalogue SHALL be rebuilt from the released texts, and a catalogue with findings of the second tier SHALL be a failure of the release.

#### Scenario: P2-CAT-006 Not what the record names
- **WHEN** a release is asked for that is not there, whose version is a path, whose model manifest is missing, whose asset file, binding file, model file or check report was changed after the release, and one whose assets load and match their digests but do not pass the second tier together
- **THEN** each is a failure of the kind of the release, no object of it is listed, and the release is not kept

### Requirement: A refusal and a failure are results
An object or a file of the model that the release does not have SHALL be a refusal with a code from a closed set. A release that cannot be opened SHALL be a failure whose kind is the release. Neither SHALL be a gRPC error, and a failure SHALL carry no path and nothing a storage wrote. A request without a release, with a kind that is not one of the six, or with a kind and no id or an id and no kind, SHALL be an invalid argument.

#### Scenario: P2-CAT-007 Refused, failed, or not a request
- **WHEN** an object and a file of the model are asked for that a release does not have; a release is asked for that is not there; a request has no release; a request names a kind that is not one of the six; and a lineage request names a kind without an id
- **THEN** the object is a refusal with the code of an unknown object and the file one with the code of an unknown file; the release is a failure of the kind of the release; and the last three are invalid arguments

### Requirement: A token, a log and a metrics endpoint
Where a token is set every call SHALL need it as a bearer token, and one without it SHALL be unauthenticated. An admitted request SHALL be logged as one line with the call, the release, the outcome and the time, without any definition. With a metrics address the service SHALL answer `GET /metrics` in the Prometheus text format and no other path, and no release, object, identifier or token SHALL be a label or a value.

#### Scenario: P2-CAT-008 Admitted, logged and counted
- **WHEN** calls come without a token, with a wrong one and with it; an admitted call is logged; and the metrics endpoint is scraped before and after calls that end well, that are refused and that are not admitted
- **THEN** only the call with the bearer token is answered; the log has one line for the admitted call with its outcome and no definition in it; and the scrapes count each call by the call and how it ended, with the releases kept open and the version, and nothing a caller wrote

### Requirement: Releases opened once
A release SHALL be opened when first asked for and kept; asked for again it SHALL not be read again. No more SHALL be kept than a number, the one opened first making room. A release that cannot be opened SHALL NOT be kept, and SHALL be found once it is complete.

#### Scenario: P2-CAT-009 Kept and making room
- **WHEN** a release is asked for twice with its files removed in between, two more are asked for where two are kept, the first is asked for again, and a version is asked for before and after it is released
- **THEN** the second answer is the first, without a read; the first has made room and, read again, is not there; and the version is refused before its release and found after

### Requirement: The process
The process SHALL print its address when it listens, answer the standard health check for the whole server and for its own name, and serve its calls over the network. It SHALL refuse to start beyond loopback without a certificate, a key and a token, and without its repository or its address.

#### Scenario: P2-CAT-010 Started and asked over the network
- **WHEN** the process is started on loopback and is asked for its health, for the objects of a release and for one of them; is started with a token and asked without and with it; and is started beyond loopback without TLS or a token, and without each thing it needs
- **THEN** it is serving, the objects are listed and the object is its page; the token is asked for; and each start that should not happen exits with 2 and the usage

### Requirement: The shipped deployment
The repository SHALL hold a manifest that deploys the catalogue service as three replicas, replaced one at a time and never fewer than two, from the compile service's image and version with the catalogue service as its command, with a secret of its own that no other manifest names. Its arguments SHALL start the service, its probe SHALL ask the metrics port, it SHALL mount the repository read-only and name no connection to an engine, and the drain and the grace period SHALL be in that order.

#### Scenario: P2-CAT-011 Started from the manifest
- **WHEN** the manifest is read, and the service is started with exactly its arguments, only paths and ports changed, with a certificate and a token, then probed, asked over TLS without and with the token, and sent the signal an orchestrator sends while a client holds its connection
- **THEN** the manifest states its replicas, its image as the compile service's, its command as a binary the image holds, and its own secret; the drain and the grace period are in order; the service starts, answers the probe, asks for the token over TLS and serves with it; and on the signal it exits cleanly and promptly
