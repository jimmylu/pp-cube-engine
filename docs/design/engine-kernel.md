# Engine kernel design

Continuation of [Engine design](engine-design.md), public edition 0.5. The layer around the kernel is described in [Semantic layer design](semantic-layer.md).

## 5 Overall design of the kernel

### 5.1 Structure

```mermaid
flowchart TB
  J["The rest of the semantic layer (same project)<br/>authoring · release and projection · permissions · planning · execution"]

  subgraph K["Compile kernel (Rust)"]
    S["pp-cube-service<br/>gRPC: Compile · ValidateModel · GetMeta · model versions"]
    C["pp-cube-compile<br/>facade: compile(model, query, ctx)"]
    A["pp-cube-adapter<br/>implements the interfaces the planner requires"]
    M["pp-cube-model<br/>contract types · loading · validation"]
    D["pp-cube-dialect<br/>dialect templates and functions"]
    U["cubesqlplanner (upstream, unmodified)<br/>semantic planning · SQL generation"]
  end

  CC["Cube Core (test environments only, for comparison)"]
  OLAP[("Presto · Druid · Doris")]

  J -->|"model bundle · query · context"| S
  S --> C
  C --> A
  C --> M
  A --> M
  A --> D
  A -->|"implements traits"| U
  C -->|"calls"| U
  S -->|"SQL · parameters"| J
  J -->|"pushes down"| OLAP
  M -.->|"the same model"| CC
```

### 5.2 Three principles

- **Upstream code is not changed.** `cubesqlplanner` comes in as a git submodule pinned to a commit; this project's code lives in the adapter layer and above. A needed change is first attempted in the adapter; when upstream really must change, the change is submitted upstream, and no local patch is kept.
- **The kernel is a pure function.** No IO, no credentials, no session state. The same model bundle, query and context give the same result. This still holds now that execution is in the project: execution is in the semantic layer's execution component, not in the kernel.
- **Dependencies point one way.** The rest of the semantic layer depends on the kernel; the kernel depends on none of it. Moving the upstream pin or changing a dialect must not require a change to authoring, release or execution.

### 5.3 Workspace

```text
pp-cube-engine/
├── vendor/cube/                 upstream repository (git submodule, pinned, read-only)
├── crates/
│   ├── pp-cube-model            contract types, YAML/JSON loading, baseline validation
│   ├── pp-cube-adapter          implements cubesqlplanner's bridge interfaces
│   ├── pp-cube-dialect          templates and functions for presto · doris · druid
│   ├── pp-cube-compile          the facade and the per-thread context cache
│   ├── pp-cube-service          the gRPC service and process entry point; the model store
│   └── pp-cube-conformance      shared execution cases, comparison with Cube Core, a domain scenario
├── templates/                   dialect templates (data files): presto · doris · druid
├── clients/                     Java and Python clients, stubs generated from the service contract
├── tools/integration-kit/       a kit for testing by hand against real engines
├── deploy/                      a three-replica deployment
└── Cargo.toml                   carries the same [patch] section as upstream
```

The upstream workspace uses its own fork of `chrono-tz`. This workspace's `Cargo.toml` carries the same `[patch]` section, and the toolchain channel is upstream's; the check script compares both with the pinned commit.

The crates of the semantic layer (meta-model, validation, authoring, release, planning, permission enforcement, execution, execution basis) join the same workspace. They are outside this document.

## 6 Design of each crate

### 6.1 `pp-cube-model`: contract and validation

- Contract types are plain data structures, shareable across threads and serialisable.
- Loading: YAML or JSON → contract types. The starting point is the YAML loading code in the upstream fixtures, which reads Cube's YAML model.
- Validation has two layers:
  - **Cube validity**: required fields, allowed type values, member references resolve, join targets exist, a cube taking part in a join has a primary key, a pair of cubes has one join.
  - **Baseline constraints**: each item in 3.5; a field outside the baseline is an error that names the field.
- The validation result is a structured list of issues, each with an object path, a rule id and a message, suitable for showing in a modelling interface.

Whether `sql` is a single-table row-level query requires parsing the SQL text. `sqlparser` is used for a syntax check: exactly one `SELECT`, one table, no `GROUP BY`, `DISTINCT`, window function or join. It only judges; it does not rewrite the text.

### 6.2 `pp-cube-adapter`: implementing the bridge interfaces

The planner reaches the model through a set of traits. The adapter implements them on top of the contract types. What B0 needs:

| Interface group | Responsibility | B0 implementation |
| --- | --- | --- |
| Model access | Definitions of cubes, dimensions, measures and segments by path; the kind of a member | Reads the contract types directly |
| Member expressions | Compiles `{CUBE}.x` and `{member}` into the template and dependency list the planner wants | Parses the brace references and produces a template of the form `{arg:N}` |
| Join graph | For a set of cubes, returns the join tree and whether each cube is multiplied | Shortest path over the join graph; the baseline has only many-to-one joins, so a unique path is returned and an ambiguous one is an error |
| Dialect tools | Time truncation, time zone conversion, timestamp conversion, interval arithmetic and so on | Calls `pp-cube-dialect` |
| Template rendering | Renders a template by name | Calls `pp-cube-dialect` |
| Query options | Converts Cube query JSON into the planner's query options | Field by field |
| The rest | Pre-aggregations, `case`, geo, multi-stage calculations, security context and so on | Returns empty; model validation guarantees they are not used |

**What was done, which differs from the 0.4 plan**: the upstream fixtures were not copied. The adapter is this project's own, about 3,500 lines; the fixtures served as a reference for how the interfaces are used. Invalid input returns an error and never panics. The repository therefore holds no file copied from upstream.

Besides bridging, the adapter does two things, both so that upstream stays unchanged:

- **Checks before planning.** The planner accepts some queries whose result is ambiguous or which the target engine cannot run. The adapter checks them against the dialect's declaration first and answers "unsupported" or a query error naming the member: an ambiguous join path, a filter on a count over repeated rows, an interval unit the dialect lacks, a feature the dialect declares it refuses.
- **One targeted rewrite after planning.** For a dialect that has the template `kernel/rolling_select` (only Druid), the planner's rolling-window `SELECT`, which left-joins the time series to the aggregate on a range of time, is written as a cross join filtered and grouped, then joined back to the series by equality on the period. It happens at the one place `statements/select` is rendered; the rows equal the other engines'; a part this form has no place for is an error, never dropped.

### 6.3 `pp-cube-dialect`: dialects

A dialect has three parts:

- **Templates**: Jinja strings, which are data. The base set and each dialect's overrides are transcribed from the JavaScript code at the pinned commit into data files, each template naming its source. The planner renders with `minijinja`; the adapter uses the same library.
- **Functions**: time truncation, time zone conversion, interval arithmetic, timestamp conversion, the period that holds an instant counted from an origin; templates plus a little Rust.
- **A declaration**: the units its interval literal takes, the session settings its SQL needs, and the features it refuses. A query that uses what its dialect does not support is answered "unsupported", naming the member; no SQL that might be wrong is generated.

| Engine | Template source | The project's own templates | Relation to Cube Core |
| --- | --- | --- | --- |
| Presto 0.296 | Base set 36, Cube's PrestoDB dialect 19 | None | Eighty-five cases, SQL equal |
| Doris 2.1.8 | Cube has no Doris dialect. Base set 34, Cube's MySQL dialect 7 | 9: time zone conversion, truncation, timestamp casts, interval arithmetic, period from an origin, approximate distinct | Nothing to compare with; accepted by execution only |
| Druid 26.0 | Base set 40, Cube's Druid dialect 7 | 5: interval literal, period from an origin, approximate distinct, equality merge key, rolling window. Two more rewrite an upstream template: the merging `select` and the time series | Of eighty-two cases, fifty-five equal; three Cube Core refuses; twenty-four its SQL fails on Druid |

**What the kernel writes itself on Druid**, where Cube Core's Druid dialect gives nothing or gives SQL that does not run:

| Feature | Cube Core 1.8.28, Druid dialect | Kernel |
| --- | --- | --- |
| Approximate distinct count | Refuses | `APPROX_COUNT_DISTINCT` |
| A period of several units from an origin | Refuses | `TIME_FLOOR(t, 'P2D', origin)` |
| A granularity with an offset; a time shift | Writes `INTERVAL 3 day`, which Druid cannot parse | `INTERVAL '3' DAY` |
| Several facts; sums over repeated rows | Joins on "equal or both null" over a `UNION ALL` of keys; Druid rejects both | Chooses the planner's `FULL JOIN` merge; joins on equality and groups by the merged keys, where rows with a null key meet |
| Rolling windows, period to date | A time series Druid cannot parse, and a join on a range | The series as `VALUES`; the range join rewritten (6.2) |

These departures follow the owner's rule: **the kernel may leave Cube Core only where it does better.** So far "better" is decidable: Cube Core gives no SQL, or SQL the engine rejects. A case states `cube_core: refuses | differs` in its manifest, and the Druid execution check asks Cube Core and Druid on every run whether that is still true. A case that states nothing must equal Cube Core.

### 6.4 `pp-cube-compile`: the facade

Three functions face outward: compile, validate, and metadata.

```rust
/// The context of one compilation. Row-level access rules arrive as filters
/// the caller has already converted.
pub struct CompileContext {
    pub dialect: DialectId,
    pub timezone: String,
    pub security_filters: Vec<FilterItem>,
    pub request_id: String,
}

pub struct Compiled {
    pub sql: String,
    pub params: Vec<ParamValue>,
    pub columns: Vec<OutputColumn>,
    pub used_cubes: Vec<UsedCube>,
    pub fingerprint: [u8; 32],
}

#[derive(Debug)]
#[non_exhaustive]
pub enum CompileError {
    /// The model is invalid or outside the baseline.
    Model(Vec<ModelIssue>),
    /// The query names a member that does not exist, uses an operator that
    /// does not fit the type, and so on. The caller can correct it.
    Query(String),
    /// The query uses a feature the dialect or the baseline level does not support.
    Unsupported(String),
    /// An internal planner error.
    Internal(String),
}

/// Compiles one query. No IO.
pub fn compile(
    model: &ModelBundle,
    query: &CubeQuery,
    ctx: &CompileContext,
) -> Result<Compiled, CompileError> {
    let query = with_security_filters(query, &ctx.security_filters);
    with_planner_context(model, ctx, |planner| planner.plan(&query))
}

/// Validates a model bundle and returns every issue.
pub fn validate(model: &ModelBundle) -> Vec<ModelIssue> {
    check_cube_rules(model)
        .into_iter()
        .chain(check_baseline_rules(model))
        .collect()
}
```

Security filters are appended as top-level filter entries of the query, beside the user's filters. They cannot end up inside a user's "or" group, because appending happens inside the facade and the caller cannot choose the position.

### 6.5 Thread model

The planner uses `Rc` throughout and cannot cross threads. So:

- The model bundle is an `Arc<ModelBundle>` and is shared across threads.
- What the planner needs (adapter objects, compiled templates) is created per thread and cached in a thread-local variable, keyed by model bundle digest and dialect; when the bundle version changes, the old cache entry stops matching.
- Compilation runs synchronously on a fixed-size pool of worker threads. The service dispatches requests to the pool and does not call the planner on the async runtime's threads.

```rust
thread_local! {
    /// Each worker thread's own planner context, keyed by bundle digest and dialect.
    static PLANNER: RefCell<Option<(ContextKey, Rc<PlannerContext>)>> = const { RefCell::new(None) };
}

fn with_planner_context<T>(
    model: &ModelBundle,
    ctx: &CompileContext,
    f: impl FnOnce(&PlannerContext) -> Result<T, CompileError>,
) -> Result<T, CompileError> {
    let key = ContextKey::new(model, ctx.dialect);
    PLANNER.with(|slot| {
        let mut slot = slot.borrow_mut();
        let reuse = matches!(slot.as_ref(), Some((cached, _)) if *cached == key);
        if !reuse {
            *slot = Some((key, Rc::new(PlannerContext::build(model, ctx)?)));
        }
        match slot.as_ref() {
            Some((_, planner)) => f(planner),
            None => Err(CompileError::Internal("planner context missing".into())),
        }
    })
}
```

### 6.6 Error model

The planner's errors are of two kinds, user errors and internal errors. The facade maps them onto the four errors of 6.4. A message returned to the caller contains member names and rules only, not physical table structure.

### 6.7 Determinism

- The six tested queries gave identical output across process runs, but the planner uses hash containers and gives no structural guarantee.
- The safeguard: a golden case for each kind of baseline query, compiled in CI by several separate processes and compared; a difference is traced into upstream and a fix submitted there.
- `fingerprint` includes the kernel version and the pinned upstream commit, for plan caching and for tracing problems. **Every kernel release and every move of the pin therefore changes every fingerprint**; a cache keyed on fingerprints misses once after an upgrade.

### 6.8 `pp-cube-service`: the service

The contract is `ppcube.engine.v1.CubeEngine`, defined in `crates/pp-cube-service/proto/engine.proto`, which governs. The draft listing of 0.4 is superseded and removed.

| Operation | Notes |
| --- | --- |
| `Compile` | Names one available model version, a dialect, a time zone and security filters; returns SQL, typed parameters, columns, the cubes used, session properties and a fingerprint. SQL is returned only when the dialect serves every data source the query reads |
| `ValidateModel` | Returns every issue; without issues, the content digest |
| `GetMeta` | The public cubes, views and members of a model version; never SQL or tables. **By identifier only; it does not search** |
| `ListModels`, `PublishModel`, `RetireModel` | Model versions; off by default, and with tokens in use they need the admin token |

As built: model versions come from shared storage, a directory or an S3-protocol bucket, and replicas follow it; data sources are mapped to dialects at start; beyond loopback the service requires TLS and a read token; health, metrics and structured logs carry no SQL, parameter values or table names; it is stateless and runs as three replicas or more.

**Its place after the scope change**: today this service is both the process entry and the outward interface. When the semantic layer's authoring, release and serving interfaces arrive, it becomes their compile part, and the model-version operations give way to release snapshots. How the interfaces merge is the semantic layer design's question.

### 6.9 Upgrading upstream

- One commit is pinned. An upgrade is a deliberate act, considered once a quarter or when a particular fix is needed. **The pin has not moved since the kernel was built, and the cost of an upgrade is still unmeasured.**
- The pinned commit should be the commit of a Cube release tag. The comparison with Cube Core uses that release's image; a commit that is not a release has no image to compare with.
- Steps:
  1. Move the submodule; re-align the toolchain, the `[patch]` section and `Cargo.lock`.
  2. Compile the adapter. Interface changes show up here.
  3. Transcribe the base templates and each dialect's overrides again and compare them, one by one, with the data files.
  4. **Go through the coupling points of 6.10.**
  5. Run the golden cases, the three engine checks and the comparison with the new Cube Core; review every SQL difference.
  6. Verify again what Druid cases state as `refuses` or `differs`. If upstream has fixed one, the statement fails; remove it and return to Cube's SQL.
- The upstream directory changes often and its interfaces carry no promise of stability. An upgrade is a change of its own, never mixed with a feature.

### 6.10 The dependency on upstream, and what the wider scope changes

Does the part that depends on Cube have to change now that the project is the whole semantic layer?

**No: neither how upstream is used nor how much of it. Nothing the semantic layer adds falls on upstream. But since 0.4 the dependency has widened in three places, which an upgrade has to check, and narrowed in one.**

**Unchanged**

| Aspect | |
| --- | --- |
| How it comes in | The planner as a submodule, unmodified, pinned, read-only; no local patches |
| What is used | The Rust planner `cubesqlplanner` only. Not Cube's Node layer, access policies or SQL interface |
| The kernel contract | Cube's model and query formats, narrowed, not extended |
| The yardstick | Cube Core at the release of the pin, in checks only; never deployed |
| Licence | Apache-2.0; a NOTICE in the repository; no upstream file copied |

Meta-model and validation, change units, release and snapshots, permission enforcement, implementation choice, execution, the execution basis, projection to a context service: all of it sits above the kernel, and none of it needs anything from upstream. Cube's own counterparts were never in use.

**Wider in three places**

| Point | Cause | The coupling | Check on an upgrade |
| --- | --- | --- | --- |
| 1. The project's own templates | Cube has no Doris dialect; its Druid dialect lacks some templates and gets some wrong | Nine Doris and five Druid templates are not upstream's, and two Druid templates rewrite upstream's. The planner calls them by name; when it changes a template's arguments they must follow | Template names and arguments |
| 2. Two places that read the planner's output | Druid joins on equality only and has no null-safe join | The rolling rewrite finds the planner's `SELECT` by the alias `"rolling_source"`. The Druid merge template finds merged keys by `COALESCE("q_l".…`, and relies on the planner choosing its `FULL JOIN` merge when that template exists | Whether those aliases and that choice remain. If not, the SQL loses its grouping or is no longer rewritten, and the goldens and the Druid check fail; it cannot pass unnoticed |
| 3. More of the planner is used | B1 is delivered | Multi-fact merging, `multi_stage` time shifts, rolling windows and time series, views, declared granularities and approximate counts rest on the planner; 0.4 had measured B0 only | Golden differences for these |

**Narrower in one**

| Point | |
| --- | --- |
| No private conventions inside the Cube contract | 0.4 meant to carry concepts Cube lacks, such as time roles and snapshot measures, in the `meta` field of a Cube model, read by the facade. They now belong to the semantic layer and are projected to an ordinary Cube model. The kernel contract can stay plain Cube, and upstream's model format can evolve without meeting private extensions |

**One new constraint**: projection must produce a valid Cube model ([Engine design](engine-design.md), chapter 4). However business metrics and dimensions are designed above, this is their limit. The projection of a technical metric uses the contract as it is: a measure of type `number`, measure `filters`, a view and `meta` ([Semantic layer design](semantic-layer.md), 4.3).

**What Cube does in its Node layer, and this project therefore does itself**

| Feature | In Cube | Here |
| --- | --- | --- |
| Relative dates | API layer | The metric service resolves them to absolute dates |
| `compareDateRange` | API layer, as several queries | The metric service splits it into several compilations |
| Default row limit | API layer | None; the metric service may set one by policy |
| Access policies, row-level security | API layer and model | Permission enforcement in the semantic layer; the kernel receives security filters and keeps them at the top level |
| Pre-aggregation matching | The planner has matching code; building and storing are in the Node layer and Cube Store | Not used and not verified; decided with query acceleration |
| Result cache, query queue | Orchestration layer | The execution component |

**Spark**: not in scope, so no fourth dialect. Whether Cube's Databricks dialect could seed one has not been looked into.

## 7 The semantic layer and the kernel

In 0.4 this chapter divided work between an external caller and the kernel. The caller's work is now in this project, in the semantic layer; the kernel's column is unchanged.

| Activity | The rest of the semantic layer | Kernel |
| --- | --- | --- |
| Editing, validating, storing and releasing assets | Authoring and release; an object-storage repository is the authority | — |
| Assets → Cube model | Release projects; the result must be a valid Cube model | Validates on load |
| Structured query → Cube query | Metric service: definitions by identifier, implementation choice, available dimensions, relative periods to absolute dates | — |
| Permission conclusions → row-level filters | Metric service enforces; the decision is an external service's | Appends the filters as top-level conditions |
| Compilation | Calls | Does it |
| Executing SQL | Execution component through an engine adapter: binds parameters, applies session properties, does not rewrite the SQL | — |
| Result handling, output control, execution basis | Does it | Supplies column information, the cubes and tables used, the fingerprint |
| Features that need several queries, such as `compareDateRange` | Splits them into several compilations and merges the results | — |

Dependencies point one way: the semantic layer calls the kernel. Search and context for agents are not in this project; it serves by stable identifier.

## 8 Baseline acceptance (as practised)

| Layer | Method | State |
| --- | --- | --- |
| Golden cases | "Model + query → SQL" stored per dialect; a change needs human review | Every pull request |
| Determinism | The same case compiled once each by several processes | Every pull request |
| Comparison with Cube Core | The same model and query given to Cube Core at the release of the pin; SQL and parameters compared, and Cube's SQL executed | Presto: eighty-five equal. Druid, in the same run as its execution: fifty-five equal, three refused, twenty-four different and rejected by the engine |
| Real engines, in containers | SQL compiled live runs on pinned Presto, Doris and Druid and is compared row by row with expected results worked out by hand | Presto 85 of 85, Doris 85 of 85, Druid 82 of 82 |
| Validator | For each baseline constraint, a model built to break it | Every one is rejected, with the issue located at the field |
| Access filters | A user filter with an "or" group plus security filters | The security conditions are always at the top-level "and" position |
| A caller's path | The Java and the Python client each drive one example: compile through the service, execute on Presto, check the answers | Every relevant pull request |
| A real environment | Testing by hand on real clusters with real models | **Not run**; the kit and its guide are ready |

Cube Core runs only in checks. It has no Doris dialect; Doris is accepted by execution.

## Appendix A: measured output

This appendix is the output measured before the kernel was built, kept as a record. Current goldens are the test snapshots in the repository.

The SQL below was generated by the planner at the pinned commit with the upstream fixtures' default templates, so it is PostgreSQL style. It was measured against a private demonstration model. In this edition the table, column and member names have been replaced with neutral ones; the structure of each statement is unchanged.

The model as named here: `sales` (sales detail, `sql_table: dw.sales_dtl`), `refunds` (refund detail) and `dim_store` (store dimension table). Each fact cube has one `many_to_one` join to `dim_store`.

**Q1. Single cube: sum, distinct count, filtered measure, ratio, with filters and a time range**

```sql
SELECT "sales".channel_cd "sales__channel_cd",
       sum("sales".amount) "sales__amount",
       COUNT(DISTINCT "sales".order_no) "sales__order_count",
       sum(CASE WHEN ("sales".category_cd = 'TOY') THEN "sales".amount END) "sales__toy_amount",
       sum("sales".amount) / NULLIF(COUNT(DISTINCT "sales".order_no), 0) "sales__amount_per_order"
FROM dw.sales_dtl AS "sales"
WHERE ("sales".sold_at >= $1::timestamptz AND "sales".sold_at <= $2::timestamptz)
  AND ("sales".is_valid = $3)
  AND ("sales".channel_cd IN ($4, $5))
GROUP BY 1
ORDER BY 1 ASC
LIMIT 1001
```

Parameters: `2026-10-01T00:00:00.000`, `2026-10-31T23:59:59.999`, `1`, `C1`, `C2`.

**Q2. Many-to-one join: a dimension from the store table, grouped by month**

```sql
SELECT "dim_store".region_cd "dim_store__region_cd",
       date_trunc('month', ("sales".sold_at::timestamptz AT TIME ZONE 'UTC')) "sales__sold_at_month",
       sum("sales".amount) "sales__amount"
FROM dw.sales_dtl AS "sales"
LEFT JOIN dw.dim_store AS "dim_store" ON "sales".store_cd = "dim_store".store_cd
WHERE ("sales".sold_at >= $1::timestamptz AND "sales".sold_at <= $2::timestamptz)
  AND ("dim_store".region_cd IN ($3, $4))
GROUP BY 1, 2
ORDER BY 2 ASC
```

**Q6. An "or" group beside other top-level filters**

```sql
SELECT sum("sales".amount) "sales__amount"
FROM dw.sales_dtl AS "sales"
WHERE ("sales".is_valid = $1)
  AND (("sales".channel_cd = $2) OR ("sales".category_cd = $3))
```

**The shape of B1 queries** (Q3 multi-fact, Q4 month to date, Q5 same period last year):

- Q3: one common table expression per fact, each joined and aggregated to the shared dimensions; then the dimension keys of all the expressions are combined with `UNION ALL` and de-duplicated into a key set, and each expression is `LEFT JOIN`ed back, with a join condition that treats nulls as equal.
- Q4: a daily time series is generated first, then range-joined to the daily aggregate and summed.
- Q5: the same period last year is the same aggregate with one year added to the time column, as a common table expression, combined with the current period the way Q3 combines facts.

All three contain `UNION ALL` inside a subquery or the generation of a time series. 0.4 concluded from this that B1 would be limited on Druid; equivalent forms that Druid 26.0 executes were found later (6.2, 6.3), and all three are supported there now.
