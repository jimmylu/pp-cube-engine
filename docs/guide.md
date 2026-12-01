# Using the kernel

The kernel turns a Cube data model, a Cube query and a compile context into SQL
and parameters for Presto, Apache Doris or Apache Druid. It never executes SQL.
What it supports is the baseline described in [the design](design/engine-design.md);
implemented behaviour is recorded in [openspec/specs](../openspec/specs). The
kernel is the compile step of a metric semantic layer that is designed in
[semantic layer design](design/semantic-layer.md) and not built yet.

## The three inputs

- **Model**: Cube's data model in YAML or JSON, narrowed to the baseline. A
  field outside it is an error, never ignored. Validate before use. A measure
  may roll over time (`rolling_window`, also `type: to_date`), be another
  measure at another time (`multi_stage` with `time_shift`) or estimate a
  distinct count (`count_distinct_approx`). A time dimension may declare
  `granularities` of its own. `views` give members of joined cubes one name
  to be queried by.
- **Query**: Cube's REST query format: measures, dimensions, segments, filters,
  time dimensions with absolute date ranges, order, limit, offset, timezone,
  and `ungrouped` for rows instead of totals.
- **Context**: the dialect, a default timezone, a request id, and the security
  filters the caller derived from its access rules.

## As a library

```rust
use std::sync::Arc;
use pp_cube_compile::{CompileContext, DialectId, PreparedModel};

let model = Arc::new(pp_cube_model::load_yaml(model_text)?);
// Validates and digests once. Keep it and compile many queries against it.
let prepared = PreparedModel::new(model)?;
let query = pp_cube_model::load_query(r#"{"measures":["sales.amount"]}"#)?;
let compiled = prepared.compile(&query, &CompileContext {
    request_id: "r-1".into(),
    dialect: DialectId::Doris,
    timezone: "UTC".into(),
    security_filters: vec![],
})?;
```

`pp_cube_compile::compile` does the same for a one-off compilation, validating
the model on every call. The planner is not thread-safe internally, but a
`PreparedModel` is `Send + Sync` and compilations on different threads share
nothing else, so compile on as many threads as there are cores.

## As a service

See [the service guide](../crates/pp-cube-service/README.md) for running,
securing and operating the gRPC service, and its `proto/engine.proto` for the
contract. Java and Python callers each have a client ([Java](../clients/java),
[Python](../clients/python)) and [an example that runs](../examples/insurance-analytics):
a portal's back end, in either language, compiling its users' questions and
executing them on Presto. Released images, a manifest for three replicas, upgrading and
rolling back are in [deploying and upgrading](deployment.md). An image also
builds from the repository root:

```sh
scripts/vendor-sync.sh
docker build -t pp-cube-engine-service .
docker run --rm -p 50051:50051 -v "$PWD/model.yaml:/model.yaml:ro" pp-cube-engine-service \
  --model v1=/model.yaml --data-source warehouse=doris --listen 127.0.0.1:50051
```

For several replicas, point each at shared storage with `--model-store`, a
directory or an S3-protocol bucket: the service reads model versions laid out
by business line, as directories of one cube or view per file, and follows
what is published there. The service guide
has the layout.

The image contains the binary and no shell, and runs as a non-root user.
`crates/pp-cube-service/examples/compile.rs` is a minimal client that compiles
one query over TLS with a token and prints the SQL, parameters and session
properties. A
loopback address inside a container is reachable only from that container; to
publish the port, listen on `0.0.0.0` with TLS and tokens as the service guide
describes.

## Using a result

- **Bind the parameters.** `sql` contains `?` placeholders; `parameters` are
  their values in order, each typed. Never splice a value into the SQL.
- **Apply the session properties.** `session_properties` lists engine settings
  the SQL needs. Presto needs `offset_clause_enabled=true` for a query with an
  offset; without it the engine rejects the statement.
- **Expect one statement, not one shape.** A query over one fact is a single
  `SELECT`. A query over several facts, or a sum over rows a join repeats,
  begins with `WITH`: one common table expression per aggregation.
- **Execute unchanged.** Run the SQL as returned, on the engine of the dialect
  you asked for. With the service, SQL is only returned when that dialect
  serves every data source the query reads.
- **Read the columns.** Each output column names its alias, the member it
  stands for, its type and, for a time dimension, its granularity.
- **Cache on the fingerprint.** It covers the model content, the query, the
  dialect, timezone, security filters, kernel version and upstream pin, and
  excludes the request id.

## Security filters

Row-level access arrives as Cube filters in the context. The kernel appends
each as a top-level condition, so a user's `or` group can never widen them, and
fails the compilation when one cannot be applied. The kernel does not decide
access: whoever calls it chooses the filters, so only the system that enforces
access should be able to call it.

## Failures

| Kind | Meaning | What to do |
| --- | --- | --- |
| model | The model is invalid or outside the baseline | Fix the model; issues name the path and rule |
| query | The query is wrong for this model or dialect | Fix the query; the message names the member or rule |
| unsupported | A recognized Cube feature the kernel or the dialect does not implement | Do not retry; the feature is not available |
| internal | The kernel or planner failed | Report it; the message carries no detail by design |

No failure returns SQL, and no message contains table names or SQL text.

## Compared with Cube Core

For every execution case, Cube Core 1.8.28 (the release of the pinned upstream
commit) was asked for the SQL of the same model and query on Presto. Its SQL
and parameters equal the kernel's in all eighty-five cases, with one difference:

- **Default row limit.** Cube's API adds `LIMIT 10000` to a query that sets no
  limit. The kernel adds none: a query without a limit compiles without one.
  A caller that wants a cap states `limit` in the query.

Two things Cube does in its API layer are the caller's here:

- **Security filters.** Cube has no separate channel for them in a REST query;
  the comparison appends them to the query's top-level filters, which is where
  the kernel puts the filters of the compile context.
- **Timezone.** The kernel takes a default from the compile context; Cube takes
  it from the query. The comparison states the effective timezone in the query.

Joins were compared separately, with the same result under both of Cube's
planners:

- Measures of a cube joined one_to_one, and count or count_distinct of a cube
  joined many_to_one, compile to the SQL Cube writes.
- A join whose condition reads a third cube joins that cube first, as Cube does.
- Sum, avg, min and max of a cube reached through a many_to_one join are
  aggregated over distinct keys, in the multi-stage SQL Cube writes.

Queries over several facts were compared the same way, forty-nine in all:

- Measures of two or three cubes over shared dimensions, with dimension
  filters, segments, measure filters, order and paging, compile to the SQL Cube
  writes. So do a measure beside one of a cube joined one_to_one, and a formula
  over measures of both.
- A fact that cannot reach a dimension or filter of the query is an error in
  Cube and a query error here.
- **A filter on a count over repeated rows** is unsupported here. For a count
  of a cube reached through a many_to_one join, Cube selects the count of
  distinct keys but compares the count of joined rows in the filter, so a
  filtered result can contradict its own column.

Rolling windows, period to date and time shifts were compared in fifty-three
more queries. What both compile is the same SQL. The kernel refuses, naming the
measure, some queries Cube compiles:

- **No time dimension.** Cube returns a windowed measure as a total over all
  time and a shifted measure unshifted. So it does for a shift along a time
  dimension the query does not have.
- **Weeks and quarters on Presto.** Cube writes `interval '1' week`, which
  Presto rejects. A window or shift of weeks or quarters, and a rolling window
  by week or quarter, are unsupported on Presto.
- **A rolling range that starts inside a period, on Presto.** Cube's series
  starts where the date range starts, so a range from the 15th by month gives
  periods from the 15th. Start the range at the start of a day, month or year.

Ungrouped queries, approximate distinct counts and declared granularities
were compared in twenty-five more queries, with the same result. Again the
kernel refuses some things Cube compiles:

- **An interval of several units without an origin** is a model error. Cube
  counts such periods from the start of the current year, so its SQL changes
  with the calendar; the kernel reads no clock.
- **A granularity counted from an origin, over a range that starts before
  it.** Cube's expression puts every row before the origin one period late.
  Give the time dimension a date range that starts at the origin or later.
- **A rolling window by a declared granularity**, and **an ungrouped query
  with measures that need an aggregation of their own** (several cubes, rows a
  join repeats, rolling or shifted), where Cube's result is partly grouped.

Views were compared in eighteen more queries, with the same result. A query on
a view is Cube's SQL for that view, which is not always the SQL of the same
query on the cubes: column names are the view's, and Cube aggregates a measure
of a cube joined one_to_one apart when it is reached through a view. The
kernel's views are narrower than Cube's: they take dimensions and measures,
not segments, declare no members of their own, and do not choose between two
join paths; a model in which two paths connect a query's cubes is still
refused.

Cube Core has no Doris dialect, so Doris output is accepted by execution only.
On Doris the periods of a rolling window are written out one by one, aligned
to the granularity: every unit and any range compile, but rolling by a
granularity needs a date range.

## Apache Druid

The Druid dialect compiles the B0 baseline: aggregates, filtered measures and
formulas, joined dimensions, every filter operator, segments, time ranges and
granularities in a timezone, order, limit and offset. That SQL is byte for byte
what Cube Core's Druid dialect writes. It also compiles approximate distinct
counts and declared granularities, which Cube Core's Druid dialect does not:
there the kernel writes its own SQL. Every case runs on Druid 26.0.0 on each
pull request.

- **Beyond Cube Core on Druid.** An approximate distinct count is
  `APPROX_COUNT_DISTINCT`, which needs no extension; Cube Core refuses the
  measure. A granularity counted from an origin is `TIME_FLOOR` with a period
  and the origin; Cube Core refuses it. A granularity with an offset uses
  `INTERVAL '3' MONTH`, where Cube Core writes `INTERVAL 3 month`, which
  Druid 26 rejects. An offset in weeks or quarters is unsupported on Druid and
  on Presto: their interval literals have neither.

- **Several SELECT statements on Druid.** Measures of several cubes, sums over rows a
  join repeats and time shifts compile. Cube Core merges their aggregates
  through a join on `a = b OR (a IS NULL AND b IS NULL)` over a union of keys,
  and Druid 26 rejects both. The kernel merges them by a `FULL JOIN` on
  equality and a `GROUP BY` of the merged keys, where rows with a NULL key
  meet. Druid runs such a join on its broker: every aggregate is a subquery,
  and one that returns more groups than `druid.server.http.maxSubqueryRows`
  (100000 by default) fails on the engine. Filter or coarsen such a query.
- **Rolling windows on Druid.** Rolling windows, period to date and running
  totals compile, by a time granularity over a date range: the periods are
  written out, as on Doris. Druid joins on equality only, so the periods are
  crossed with the daily aggregate on the broker and filtered by the window,
  where the other engines join on the range. The crossed rows are periods
  times aggregate rows: keep the date range and the other dimensions of a
  rolling query on Druid small. Cube Core's SQL for these does not parse on
  Druid.
- **Refused by name on Druid:** ungrouped queries. A Druid scan cannot be
  ordered by a column other than time.
- **Apply the query context.** Every Druid result declares
  `useApproximateCountDistinct=false`; without it Druid estimates
  `COUNT(DISTINCT)`. It does not change a `count_distinct_approx` measure,
  which is always an estimate.
- **Datasources and time.** Druid has one schema, `druid`, and one timestamp
  column a datasource, `__time`: a model for Druid names its tables
  `druid.<datasource>` and its time dimension `{CUBE}.__time`.
- **NULL handling.** Druid 26 by default stores a NULL number as 0 and a NULL
  string as empty. The SQL is the same either way, but a filter such as
  `IS NOT NULL` on a number then holds for every row. Results equal the other
  engines' with `druid.generic.useDefaultValueForNull=false`.
- **Merge buffers.** Two exact distinct counts in one query need three merge
  buffers; Druid's smallest example configuration has two.

## A domain scenario

Besides the feature cases, a property-insurance scenario is kept with the
kernel: a model of policies, earned premium, claims, payments, reserves and
cessions, and thirty-three business questions. Twenty-six compile, to the SQL
Cube Core writes; fifteen of those are executed on both engines. The seven
that do not are a reviewed list, each with its reason:

- a ratio of two facts as one measure, and two facts over time, which Cube
  refuses too (#89): select both measures and divide in the caller;
- year to date by quarter on Presto (#90);
- a filter on a count over repeated rows (#83);
- relative date ranges and `compareDateRange`: resolve the dates in the caller;
- hourly granularity.

Two things a model author should know from it: two join paths between the
same cubes are refused, so a dimension is joined from one place; and a ratio
of counts needs `CAST(... AS DOUBLE)`, or Presto divides integers.

One thing a caller on Presto should know: a prepared statement travels in an
HTTP header, as it does through Presto's JDBC driver, and the SQL of a growth
measure by a dimension is long. The scenario's query is 8.4 KB encoded, over
the server's default header limit of 8 KB, and was refused with an HTTP error
before it ran. Raise `http-server.max-request-header-size`, or send the
statement with its values written in.

## Not supported yet

Relative date ranges, and on Apache Druid everything listed under it above.
See [performance](performance.md) for latency figures.
