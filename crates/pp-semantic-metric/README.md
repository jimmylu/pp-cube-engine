# pp-semantic-metric

A query by business metric, checked against a release and planned. The design is [Semantic layer design](../../docs/design/semantic-layer.md), 7.1, steps 3 and 4.

A caller names a business metric and dimensions by their ids. Which view, which measure and which of several implementations is the layer's to say:

```rust
use pp_semantic_metric::{parse, plan};
use pp_semantic_projection::Bindings;

let bindings = Bindings::read(&bindings_json)?; // releases/<version>/bindings.json
let query = parse(r#"{
  "metric": "paid_total",
  "dimensions": ["line_of_business"],
  "time": { "from": "2026-01-01", "to": "2026-03-31", "granularity": "month" }
}"#)?;
let plan = plan(&bindings, &query)?;
// plan.query is the Cube query for the kernel, on the model of the same release.
```

`plan` is a function of the query and the binding file. It reaches no engine, no store and no clock, and it compiles nothing.

## The query

| Key | Is |
| --- | --- |
| `metric` | The id of a business metric. The only key that has to be there |
| `dimensions` | Ids of dimensions to group by |
| `time` | `from` and `to`, days written `2026-01-31`, both included, by the time the metric is counted by; `granularity`: `day`, `week`, `month`, `quarter`, `year`, or absent for one value of the whole period |
| `filters` | Each a `dimension`, an `operator` (`equals`: one of the values; `notEquals`: none of them) and `values`. All hold |
| `needs` | `freshness`: data at least this fresh (`realtime`, `intraday`, `daily`); `exactness`: `exact` refuses an approximate implementation |
| `implementation` | One technical metric and no other: to reconcile or to investigate |
| `limit` | 1 to 50000 rows |
| `timezone` | The zone days and granularities are in; UTC when absent |

A structure is an object with its keys, and a key that is not listed is refused.

## Which implementation answers

They are tried in the order of the binding file, larger priority first; the first that fits is taken. An implementation fits when:

- it is not deprecated;
- its view has a field for every dimension the query groups or filters by;
- the period of the query lies within the days it covers; without a period, it covers all time and is not shifted or accumulated over time;
- for each dimension of its scope, an `equals` filter of the query has only values it covers;
- it is exact if the query needs that, and at least as fresh as the query needs;
- it is the one the query names, if it names one.

`plan.considered` lists every implementation with `chosen`, `fits` (one before it answers) or `does_not_fit`, and every reason for the last, not the first one found.

## The plan

The business metric as the release has it; the implementation as the binding file describes it, with its definition and its differences from the primary one; `considered`; the Cube query, which orders its rows by time and then by the dimensions as asked; the time zone to compile with; and `columns`: for each member asked for, in order, whether it is a dimension, the time or the metric, and its id.

## A refusal

A value, not a message to read: `code`, `at` (the place in the query), `message`, and for `no_implementation` the implementations with their reasons.

| Code | When |
| --- | --- |
| `invalid_query` | A key, a day, an id or a value is not what it has to be |
| `unknown_metric` | The release has no such business metric |
| `unknown_dimension` | No metric of the release can be asked by it |
| `time_dimension` | A time dimension as a grouping or in a filter; time is asked by `time` |
| `unknown_implementation` | The metric has no implementation of the id the query names |
| `no_implementation` | None fits |

Reasons of an implementation: `deprecated`, `not_requested`, `dimension_not_supported`, `period_required`, `coverage_needs_period`, `period_not_covered`, `scope_not_covered`, `not_exact`, `not_fresh_enough`.

## What it is not yet

[pp-semantic-compute](../pp-semantic-compute/README.md) executes a plan; this crate does not. It plans a metric on one view; it does not check additivity or cardinality; the asker's permissions are not a condition of the choice; and which release is in effect is the caller's to say.
