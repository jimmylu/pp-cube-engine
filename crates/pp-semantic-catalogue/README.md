# pp-semantic-catalogue

The catalogue of a release, read-only: its assets held to the record of the release, what is derived from them, the generated model and what refers to what. The design is [Semantic layer design](../../docs/design/semantic-layer.md), 7.4.

It answers five questions about one release, without a network, without a runtime and without an engine:

| Question | Call |
| --- | --- |
| Which versions does a business line have, and what does each hold? | `releases` |
| What is in this release? | `Release::objects` |
| What is this asset, as released and as the catalogue reads it? | `Release::object` |
| What model was generated from it? | `Release::generated`, `Release::generated_file` |
| What refers to what, and what rests on this? | `Release::lineage` |

```rust
use pp_semantic_catalogue::{releases, AssetKind, Release};
use pp_semantic_release::Directory;

let repository = Directory::new("/mnt/semantic");
for record in releases(&repository, "property/claims")? {
    println!("{} {}", record.version, record.model_digest);
}

let release = Release::open(&repository, "property/claims", "2026-12")?;
for object in release.objects(Some(AssetKind::Dataset)) {
    println!("{} version {}", object.id, object.version);
}
let page = release.object(AssetKind::TechnicalMetric, "tm_paid_total").unwrap();
println!("{}", page.facts["effective_definition"]);
```

`AssetKind` and `CHAIN`, the order of the six kinds, are re-exported from [pp-semantic-model](../pp-semantic-model/README.md); `Repository` is the trait of [pp-semantic-release](../pp-semantic-release/README.md), and `Directory` its one implementation.

## Opening a release

`Release::open` reads one release and holds it to its record. Everything that is not so is one kind of error, `Error::Release`, and its message names the release, not the storage:

- the model manifest is there, and the record is there and parses;
- the record and the manifest name the same model digest;
- the binding file is the one the record names by digest, and loads;
- every asset the record lists is read, has the digest the record states, loads, and is the kind, id and version the record lists;
- the catalogue rebuilt from those assets has no finding of the second tier;
- the files of the model assemble, and their digest is the one the record states;
- the report of the data checks, when the record names one, has the digest the record states.

A name that is not a name a release can have is `Error::Name`, before anything is read. The model is read from the release and not projected again: a release stays a function of files.

## The objects

`objects` gives every asset of the release, or of one kind, by kind in the order of the chain and then by id. Each has its version, its name where it has one, its owner, and what it generates: a dataset the cube named after it, an analysis view the Cube view named after it, a technical metric the measure its binding names on its view, the other three kinds nothing.

`object` gives one asset:

| Field | Is |
| --- | --- |
| `file`, `digest` | Where it is in the release, and the digest its record states |
| `definition_text`, `definition_json` | The file as released, and the same document as JSON |
| `facts` | What the catalogue derives for its kind, as JSON |
| `checks` | The entries of the release's check report that are about it; `null` when the release kept no report |

What `facts` holds:

| Kind | Holds |
| --- | --- |
| Dimension | Nothing beyond its document: `{}` |
| Dataset | `grain`; `fields[]` with `name`, `type`, `dimension`, `description` and the `columns` it reads; `measures[]` with `name`, `agg`, `field`, `additivity`, `filters`, `unit`, `description`; `joins[]` with `to`, `relationship`, `on[]`; `mandatory_filters[]`; `limits` |
| Analysis view | `root`; `paths[]`; `members.measures[]` and `members.fields[]` with `name`, `path`, `dataset`, and for a field `type` and `dimension`; `unreached_dimensions[]` |
| Business metric | The binding file's entry, as `GetMetric` of the metric service returns it |
| Technical metric | `implements`, `view`, `calculation`, `expr`, `inputs[]`, `window`, `agg_time_dimension`, `profile`, `coverage`, `priority`, `baseline`, `deviation`; and what is derived: `effective_definition` as text, `differences[]` as text, `member` |
| Baseline | `metric`, `source`, `rows[]`, `reconciled_by[]` |

A field without `expr` reads the column of its name. A field with `expr` reads the columns the expression names as `{CUBE}.<column>`; an expression that names none in that form gives no column. Nothing is parsed as SQL.

## The generated model

`generated` lists the files the release wrote: the cubes, the views and the binding file, each with its path, kind and name. `generated_file` gives one by name with its text. The files are read from the release; they are not projected again.

## Lineage

`lineage` gives the references of the release's semantic model as a graph of nodes and references, and for one asset what it refers to, what refers to it, what it rests on and what rests on it through any number of steps. It is `None` when the release does not have that asset.

The nodes are the six kinds of asset and the tables the datasets read; a table is named by its data source and its table. The references are these, and every name in them is one the second tier has resolved:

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

## The records of a line

`releases` lists the versions of a business line whose record and model manifest are both there, each with the model's digest, the number of assets of each kind in the order of the chain, and how the data checks ended if a report was kept. A version whose manifest is missing is one whose release was interrupted, and is not listed. The records are read on each call, so a release made a moment ago is listed at once.

## What it is not yet

It reads no draft and no change unit, keeps no version of an object across releases, says nothing about which version is in effect, and computes no impact beyond what rests on an object. It reaches no engine, so it knows no structure of a table and no profile of a column. A bucket by the S3 protocol is not read; `Directory` is the one repository.

## Tests

`cargo test` releases the example assets of the meta-model into a directory and opens them.
