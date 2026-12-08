# Design

## Context
The interface, the five calls and the decisions are in `docs/design/semantic-layer.md` 7.4 and in the archived change `2026-12-09-design-asset-read-service`; the requirements are in `specs/catalogue-service/spec.md`. What exists today: `pp-semantic-model` (asset types, `Catalogue`, `load`, `load_value`), `pp-semantic-projection` (`Bindings`), `pp-semantic-release` (`Repository`, `Directory`, `catalogue`, the layout of a release and its record), and `pp-semantic-compute`'s `Snapshot::open`, whose checks of manifest, record, binding file and model are the model for opening a release. `pp-semantic-service` is the model for a gRPC process in this repository: tonic, a bearer token, the standard health check, a Prometheus endpoint, one line of log per admitted call, a bounded cache of opened releases, a drain on a signal.

## Goals / Non-Goals

**Goals:**
- A library that answers the five questions about a release without a network and without a runtime, so that it can be tested on files and hosted elsewhere later.
- A process that offers it over gRPC with the same protections as the metric service.

**Non-Goals:**
- Sharing host code with the metric service, or changing that service.
- A client library; the proto file carries the Java options so that one can be generated later.

## Decisions

**Two crates.** `pp-semantic-catalogue` is the library: opening a release, the objects, the facts of each kind, the references, the files of the model, the records of a line. It depends on `pp-semantic-model`, `pp-semantic-projection`, `pp-semantic-release`, `pp-cube-model` and `pp-cube-compile` (for `assemble` and `model_digest`), and on nothing that speaks gRPC or runs a runtime. `pp-semantic-catalogue-service` is the proto file, the handlers, the host and the binary `ppcube-catalogue-service`. One crate was the alternative; two keep the questions testable on files and let the process stay thin, as `pp-semantic-service` is over `pp-semantic-compute`.

**The host is written again, not shared.** The token check, the constant-time compare, the health service, the metrics endpoint, the bounded cache and the drain are small and are written in the new crate. Sharing them would mean either a crate both services depend on, or the catalogue service depending on `pp-semantic-service`, which links the kernel and the engine clients into a process that is to hold no credential of an engine (decision 28). About 150 lines are held twice; a later change can put them in one place. Moving the metric service onto a shared crate was considered and not done here: it would change a delivered service inside a capability pull request.

**Opening a release.** The library reads in this order and has one kind of error, the release: the two names are names a release can have; the model manifest is there; the record is there and parses; the manifest and the record name the same model; the binding file is the one the record names by digest and loads; every asset the record lists is read, has the digest the record states, loads, and is the kind, id and version the record lists; the catalogue is rebuilt from those assets and has no finding of the second tier; the model files assemble and their digest is the one the record states; the report of the data checks, when the record names one, has the digest the record states. The storage's own words are not repeated in the message, as in `Snapshot::open`. Reusing `Snapshot::open` was the alternative; it would make the catalogue depend on `pp-semantic-compute` and, through it, on execution, for a function that reads a repository.

**What is derived is JSON built from the typed assets.** Most asset types implement `Deserialize` only. The library builds `serde_json::Value` for what it derives, with small functions that name the enums, instead of adding `Serialize` to the meta-model: a second rendering of the same documents in `pp-semantic-model` would be a contract of its own for one consumer. The document itself is returned as JSON by converting the released YAML, which is what `load` does internally.

**The shapes of `facts_json`.** For a dataset: `grain`, `fields[]` (`name`, `type`, `dimension`, `description`, `columns[]`), `measures[]` (`name`, `agg`, `additivity`, `unit`, `description`, `field`), `joins[]` (`to`, `relationship`, `on[]`), `mandatory_filters[]`, `limits`. For a view: `root`, `paths[]`, `members.measures[]` and `members.fields[]` (`name`, `path`, `dataset`, and for a field `type` and `dimension`), `unreached_dimensions[]`. For a business metric: the binding file's entry, as `GetMetric` returns it. For a technical metric: `implements`, `view`, `calculation`, `inputs[]`, `agg_time_dimension`, `profile`, `coverage`, `priority`, `baseline`, `deviation`, and what is derived: `effective_definition` as text, `differences[]` as text, `member`. For a baseline: `metric`, `source`, `rows[]`, and `reconciled_by[]`. For a dimension: an empty object. The tests hold the keys the scenarios name; the rest is the library's own shape, which the front end reads from this list.

**A field's columns.** A field without `expr` reads the column of its name. A field with `expr` reads the columns the expression names as `{CUBE}.<column>`, found by scanning for that form; an expression that names none in that form gives no column, and nothing is parsed as SQL. The meta-model documents the form but does not check it.

**What generates what.** A dataset generates the cube named after it, an analysis view the Cube view named after it, which is how `pp-semantic-projection` names them. A technical metric generates the measure the binding file names in `member`. The other three kinds generate nothing.

**Lineage** is computed when a release is first asked for it and kept with the release: the nodes sorted, the references without repeats, the closures by a breadth-first walk over the references and back. A table is a node named by its data source and its table, not an asset.

**The records of a line** are read on each call: one listing of `<line>/releases/`, then the record and the manifest of each version. They are not kept, so that a release made a moment ago is listed at once. A version whose manifest is missing is one whose release was interrupted, and is not listed.

**Blocking work.** Opening a release reads files and is done in `spawn_blocking`, as the metric service opens a snapshot.

**What the metrics are called.** `ppcube_catalogue_requests_total{rpc,outcome}`, `ppcube_catalogue_releases_open`, `ppcube_catalogue_build_info{version}`.

## Risks / Trade-offs
- **The shapes of `facts_json` are a contract for a front end that does not exist yet.** → The design lists them, the tests hold the keys the scenarios name, and a later change that alters a shape says so in its spec delta.
- **Host code is held twice.** → Contained in two files; noted here so that a later change can merge them.
- **Memory.** An open release holds its assets, the catalogue, the binding file, the model's files and the lineage graph; the number kept is bounded by `--max-releases`. A line with thousands of assets is larger than anything in the fixtures: `GetLineage` answers with the whole graph in one message. → The bound is a flag; sizes are measured on a real line when one exists.
- **`ListReleases` reads two small files per version on every call.** → Fine for tens and hundreds of versions; if a line keeps thousands, the records are kept with a listing that is refreshed.

## Migration Plan
A new deployment beside the other two, from the same image with another command and a secret of its own. Nothing existing changes, so rolling back is removing it.
