# pp-semantic-compute

A query by business metric, computed on a release: planned, compiled by the kernel, executed on Presto or Druid, and answered with what the answer rests on. The design is [Semantic layer design](../../docs/design/semantic-layer.md), 7.1.

```sh
ppcube-metric plan    --repository /mnt/semantic --line property/claims --version 2026-12 \
                      --query query.json
ppcube-metric compute --repository /mnt/semantic --line property/claims --version 2026-12 \
                      --query query.json --connections connections.yaml
```

`plan` prints how the query would be answered and reaches no engine. `compute` runs it and prints the answer. The query is the one of [pp-semantic-metric](../pp-semantic-metric/README.md); `--query -` reads it from standard input. The connection file is the one of [pp-semantic-execute](../pp-semantic-execute/README.md).

Exit 0 with the document on standard output; 1 with the reason on the error stream, a refusal as JSON; 2 for a command that is not understood.

## The answer

```json
{
  "columns": [
    { "id": "loss_line", "kind": "dimension" },
    { "id": "payment_date", "kind": "time" },
    { "id": "paid_losses", "kind": "metric" }
  ],
  "rows": [
    ["LIABILITY", "2026-01-01T00:00:00", 3000],
    ["MOTOR", "2026-01-01T00:00:00", 500]
  ],
  "basis": { "release": {}, "metric": {}, "implementation": {}, "considered": [],
             "query": {}, "cube_query": {}, "timezone": "UTC", "statement": {} }
}
```

- Columns are named by what was asked: a dimension or the business metric. No member of a view is in an answer's columns.
- Rows come by time, then by the dimensions as asked, on every engine.
- A time is `2026-01-01T00:00:00`, the start of its span in the query's time zone. The metric is a number. A value there is none of is `null`.

## The basis

| Part | Says |
| --- | --- |
| `release` | The business line and version, and the digests of the model and of the binding file |
| `metric` | The business metric, its version, name, unit and precision as that release has them |
| `implementation` | The technical metric that answered, its view, data source and profile, what it computes, and in what it differs from the primary one |
| `considered` | Every implementation of the metric with why it was or was not taken |
| `query`, `cube_query`, `timezone` | What was asked, and what the kernel was given |
| `statement` | The data source and engine, the kernel's fingerprint, the digest of the SQL and the number of parameters |

The SQL text is not in the basis: the Cube query and the release give it again, and its digest tells whether they did.

## A release is held to its record

`Snapshot::open` takes a business line and a version only as names a release can have, so that neither is a path to somewhere else. It reads `releases/<version>/` and `models/<version>/` and refuses a release that is not complete (no manifest), whose binding file is not the one the record names by digest, or whose model, assembled, has another digest than the record's. What was changed after a release is not computed on.

## What fails, and how it says so

| | When |
| --- | --- |
| `Refused` | The query cannot be planned; the refusal of `pp-semantic-metric`, unchanged |
| `Release` | The release cannot be computed on |
| `NoConnection` | The connection file has no data source of the implementation's name |
| `Compile` | The kernel did not compile the plan; its message carries no SQL |
| `Execute` | The engine gave no rows: the kind, and nothing the engine wrote |
| `Answer` | The rows are not what the statement was compiled to return |

## As a library

```rust
use pp_semantic_compute::{compute, Snapshot};

let snapshot = Snapshot::open(&repository, "property/claims", "2026-12")?;
let answer = compute(&snapshot, &query, &connections)?;
```

`Engines` is what `compute` needs of the engines: the dialect of a data source and the rows of a compiled statement. `Connections` implements it.

## What it is not yet

[pp-semantic-service](../pp-semantic-service/README.md) offers it over gRPC. No execution is recorded: the basis is returned with the answer and kept nowhere. There is no caller's identity, so no row-level scope, quota or masking. Which release is in effect is the caller's to say. Doris is not executed on.

## Tests

`cargo test` computes against a stand-in engine that answers as Presto and as Druid write their rows. `tests/engines.rs` computes metrics on a real Presto and a real Druid holding the conformance fixture and expects the numbers the execution cases expect; it is not run by `cargo test`, as its first lines say.
