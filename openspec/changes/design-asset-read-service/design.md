# Design

The interface of a read-only service for the assets of a release, for the catalog, generated model and lineage pages of the product's first step. The owner chose this as the next piece of work on 2026-12-08: the interface is designed here and in `docs/design/semantic-layer.md` 7.4, and one change builds it afterwards. Nothing is built by this change.

## What is decided, and what is open

Decided by the owner: a read-only service for the assets of a release; the interface first, then one change; no identity and no permission in it.

Open for the owner, with what is recommended:

| # | Question | Recommended | The other way |
| --- | --- | --- | --- |
| 1 | Where does it run? | A process of its own, `ppcube-catalogue-service`, from the same image as the other two services and with a token of its own | A second gRPC service in `ppcube-metric-service`, sharing its listener, token and release cache |
| 2 | How are the answers shaped? | Identifiers, kinds and outcomes as typed fields; documents and what is derived from them as JSON strings, as the metric service does | Typed messages throughout |
| 3 | Does the first build carry the list of releases and the checks a release kept? | Yes: a page cannot choose a version without the first, and the Quality tab is the second | Leave both to later changes |

The rest of this document describes the service as recommended.

## Where it runs

The logic is a library, `pp-semantic-catalogue`: it opens a release, holds it to its record, and answers questions about its assets. The gRPC service is a thin layer over it, as `pp-semantic-service` is over `pp-semantic-compute`.

A process of its own is recommended for the reasons that made the metric service one (decision 14), turned to this service:

- It needs no engine and so holds no credential of one. The process a browser reaches through the gateway for reading definitions is not the process that holds connections to engines.
- Its token can be given to callers that may read definitions and not ask metrics.
- Reading definitions is light and frequent; computing is heavy and bounded by engines. In one process the first would wait behind the second.

What speaks for one process is fewer pieces to deploy and one release read once. Since the logic is a library and the gRPC layer is small, the choice can be changed later without touching the library.

## What it reads

Everything comes from one release, named by business line and version, and from nowhere else:

| Reads | Held to |
| --- | --- |
| `releases/<version>/release.json` | it parses; its names are the names of a release |
| `releases/<version>/assets/<kind>/<id>.yaml`, for every asset the record lists | the sha256 the record states for it |
| `releases/<version>/bindings.json` | the digest the record states |
| `models/<version>/…`, the manifest first | the manifest is there, and the model's digest is the one the record and the manifest state |
| `releases/<version>/checks.json`, when the record names one | the digest the record states |

The catalogue is rebuilt from the released texts by `pp_semantic_release::catalogue`, the function the release used. A release whose assets do not load, or whose catalogue has findings of the second tier, is a failure of the release: a release is built from assets that pass. The model is not projected again; its files are read as the release wrote them.

A release is opened when first asked for and kept, as a snapshot is (7.2); a version is never replaced, so nothing has to be read again. The number kept is bounded.

## The calls

```proto
syntax = "proto3";
package ppcube.catalogue.v1;

service CatalogueService {
  rpc ListReleases(ListReleasesRequest) returns (ListReleasesResponse);
  rpc ListObjects(ListObjectsRequest) returns (ListObjectsResponse);
  rpc GetObject(GetObjectRequest) returns (GetObjectResponse);
  rpc GetGeneratedModel(GetGeneratedModelRequest) returns (GetGeneratedModelResponse);
  rpc GetLineage(GetLineageRequest) returns (GetLineageResponse);
}

message Release { string business_line = 1; string version = 2; }

message ListReleasesRequest { string business_line = 1; }
message ListReleasesResponse {
  oneof result {
    Releases releases = 1;
    Failure failure = 2;                // the line's releases cannot be read
  }
}
message Releases { repeated ReleaseRecord releases = 1; }
message ReleaseRecord {
  string version = 1;
  string model_digest = 2;
  repeated KindCount assets = 3;        // every kind, in the order of the chain
  optional Checks checks = 4;           // absent when the release kept no report
}

message ListObjectsRequest { Release release = 1; optional AssetKind kind = 2; }
message ListObjectsResponse {
  oneof result {
    Objects objects = 1;
    Failure failure = 2;                // FAILURE_KIND_RELEASE
  }
}
message Objects { repeated ObjectSummary objects = 1; }
message ObjectSummary {
  AssetKind kind = 1;
  string id = 2;
  uint32 version = 3;
  optional string name = 4;
  optional string owner = 5;
  Generated generates = 6;
}

message GetObjectRequest { Release release = 1; AssetKind kind = 2; string id = 3; }
message GetObjectResponse {
  oneof result {
    Object object = 1;
    Refusal refusal = 2;                // REFUSAL_CODE_UNKNOWN_OBJECT
    Failure failure = 3;                // FAILURE_KIND_RELEASE
  }
}
message Object {
  ObjectSummary summary = 1;
  string file = 2;                      // the key of the asset in the release
  string digest = 3;                    // what the record states for it
  string definition_text = 4;           // the file as released
  string definition_json = 5;           // the same document as JSON
  string facts_json = 6;                // what the catalogue derives for the kind
  optional string checks_json = 7;      // the report's entries about this object; absent without a report
}

message GetGeneratedModelRequest { Release release = 1; optional string name = 2; }
message GetGeneratedModelResponse {
  oneof result {
    GeneratedModel model = 1;
    Refusal refusal = 2;                // REFUSAL_CODE_UNKNOWN_FILE
    Failure failure = 3;
  }
}
message GeneratedModel {
  string model_digest = 1;
  repeated ModelFile files = 2;         // without a name: every file, without text
}
message ModelFile { string path = 1; ModelFileKind kind = 2; string name = 3; optional string text = 4; }

message GetLineageRequest { Release release = 1; optional AssetKind kind = 2; optional string id = 3; }
message GetLineageResponse {
  oneof result {
    Lineage lineage = 1;
    Refusal refusal = 2;
    Failure failure = 3;
  }
}
message Lineage {
  repeated Node nodes = 1;              // every asset of the release and every table its datasets read
  repeated Reference references = 2;    // every reference among them
  optional Focus focus = 3;             // when an asset is named
}
message Focus {
  repeated Reference references = 1;    // what it refers to
  repeated Reference referenced_by = 2; // what refers to it
  repeated Node depends_on = 3;         // what it rests on, through any number of steps
  repeated Node dependents = 4;         // what rests on it, through any number of steps
}
```

The sketch fixes the calls, their inputs and what each returns. Field numbers, enum values and the JSON shapes are settled by the change that builds it. The enumerations: `AssetKind` is the six kinds in the order of the tree (dimension, dataset, analysis view, business metric, technical metric, baseline); `GeneratedKind` is none, cube, view, measure; `ModelFileKind` is cube, view, binding; `NodeKind` is the six kinds and table; `ReferenceKind` is one for each row of the table of references below. `Refusal` and `Failure` have the shape they have in `ppcube.metric.v1`, with the codes named here; whether the catalogue's proto file imports them or states its own is the build's choice.

**Results.** As in the metric service, a refusal and a failure are results and neither is a transport error. A request without a release, or with a kind that is not one of the six, is an invalid argument. A release that is not there, not complete or not what its record names is a failure of the release. An object, or a file of the model, that the release does not have is a refusal.

**Protections.** The same as the metric service (7.2): a token as a bearer token where one is set; TLS and a token required beyond loopback; the standard health check; a metrics endpoint that counts calls by call and outcome and holds no identifier; one line of log per admitted call with the call, the release, the outcome and the time, and no definition in it.

### ListReleases

The versions of a business line whose record and model manifest are both there; the manifest is written last, so a release that was interrupted is not listed. Opening a version is what verifies it. A line with no release is an empty list; a name that is not a name a line can have is an invalid argument. Nothing says which version is in effect.

### ListObjects

Every asset of the release, by kind in the order of the tree and then by id. `generates` says what the release generated from it: a dataset a cube named after it, an analysis view a Cube view named after it, a technical metric a measure on its view, named `<view>.<technical metric>`, and nothing for a business metric, a dimension and a baseline, which are in the binding file or in no generated file.

### GetObject

`definition_text` is the file as released, byte for byte. `definition_json` is the same document converted to JSON, which is what an editor's form is built from. `facts_json` holds what the catalogue derives, by kind:

| Kind | Holds |
| --- | --- |
| Dimension | The values, the attributes, the parent and where the values are governed, as declared |
| Dataset | The grain; the fields with the dimension each stands for; the measures with the field each aggregates, its aggregation and its additivity; the joins; the mandatory filters; the limits. For each field, the column it reads: the column of its name, or the columns its `expr` names as `{CUBE}.column` |
| Analysis view | The root and the paths; the members it offers, each with the path, the dataset it comes from and the dimension a field stands for; the dimensions of the release that no field of the view stands for |
| Business metric | The implementations in the order they are tried, each with its profile, coverage, dimensions, what it computes and in what it differs from the primary: the binding file's own content, which is what `GetMetric` returns |
| Technical metric | What it implements and at which version; its view, calculation, time member, profile, coverage, priority, baseline and deviation; the effective definition as text; in what it differs from the primary implementation; the measure it generates |
| Baseline | The business metric it holds values of, its source and its rows; the technical metrics reconciled with it |

`checks_json` is the array of the report's `checks` entries whose `asset` is this object, as the report wrote them. The report says the days it asked about; it does not say when it ran.

### GetGeneratedModel

Without a name: every file of the model, cubes and views, and the binding file, with its path, kind and name and without text. With a name: that one file with its text. The texts are the files the release wrote, under `models/<version>/`, which the compile service reads, and `releases/<version>/bindings.json`.

### GetLineage

The graph of the release's semantic model, read from the assets and not from the generated model: only there are the business metric, the dimension and the baseline. Nodes are the six kinds of asset and the tables the datasets read. A table is named by its data source and its table; it is not an asset and has no id. The references:

| From | To | How |
| --- | --- | --- |
| Dataset | Table | it reads it |
| Dataset | Dimension | a field stands for it |
| Dataset | Dataset | a join to it |
| Analysis view | Dataset | it starts at it, or reaches it on a path |
| Analysis view | Dimension | a field stands for it in this view |
| Technical metric | Business metric | it implements it |
| Technical metric | Analysis view | it is defined on it |
| Technical metric | Technical metric | an input is it |
| Technical metric | Baseline | it is reconciled with it |
| Baseline | Business metric | it holds values of it |
| Baseline | Dimension | a row is sliced by it |
| Dimension | Dimension | it is its parent |

Every name in the table is one the second tier has resolved, so no reference is dangling. `depends_on` and `dependents` are the closures of the references, forward and backward, without the object itself. The graph of a release is computed once and kept with it.

## What is new code, and what exists

Exists and is used as it is:

- `pp-semantic-model`: the asset types, `Catalogue` with `view_members`, `effective_definition`, `differences`, `primary`, `implementations`; the JSON Schema; `load_value`.
- `pp-semantic-projection`: `Bindings`, which is what the generated measures and the implementations are read from.
- `pp-semantic-release`: `Repository`, `catalogue`, the layout of a release and its record.
- `pp-semantic-compute`: `Snapshot::open`, whose checks of the manifest, the record, the binding file and the model are the model for the catalogue's own.
- `pp-semantic-service`: the token, the health check, the metrics endpoint, the log line, the bound on what is kept.

New:

- `pp-semantic-catalogue`: opening a release's assets and holding them to the record; the summary of each asset and what it generates; the facts of each kind; the references and their closures; the files of the generated model; the records of a line.
- The gRPC service and its process: the proto file, the handlers, the cache, the manifest of the deployment.

Two things the catalogue computes that nothing computes today: the references, and the dimensions a view cannot reach. The first is a walk over the assets; the second is the set of the release's dimensions minus those a field of the view stands for.

## What it does not do

- It reaches no engine. No data, no structure of a table, no profile of a column: the data source and the table a dataset names are returned as names.
- It reads no draft, no change unit and no index database; it writes nothing.
- It does not know who asks. The token admits a caller, as in the metric service; nothing is filtered by caller, and the Permissions tab has nothing behind it.
- It takes no phrase and no keyword, and it does not search.
- It does not say which version is in effect, and it does not keep the versions of an object across releases or the change units that touched it: the History tab waits for a change of its own, which reads the records of a line.
- It does not compute the product's impact list of 5.7 beyond `dependents`: the groups granted a metric and the checks that have to run again are not in a release.
- It does not offer the JSON Schema of a kind. That belongs to the editors.

## Why not extend the metric service

`MetricService` answers what can be asked of a release: rows, plans, the business metrics with their implementations. The catalogue answers what a release holds. They read the same files and can be deployed together or apart; what they return is read from the record, the assets, the binding file and the model of one release, so they cannot disagree about a release. For a business metric both return the binding file's content, `GetMetric` for the metric page and `GetObject` for the object's page.
