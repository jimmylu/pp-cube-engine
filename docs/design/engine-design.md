# Engine design

| Item | Value |
| --- | --- |
| Version | 0.8, public edition |
| Date | 2026-12-08 (0.7: 2026-12-03; 0.5: 2026-12-01; 0.4: 2026-11-19) |
| Scope | The compile kernel inside the metric semantic layer: its contract, and the Rust implementation that compiles a query into physical SQL |
| Contract basis | The Cube (cube.dev) data model and query format |
| Reused open source | Cube's Rust planner `cubesqlplanner`, pinned to commit `486f0d26` (Cube release 1.8.28), Apache-2.0 |
| Engines | Presto 0.296, Apache Doris 2.1.8, Apache Druid 26.0. Apache Spark is not in scope |

This is the public edition of the design. It covers the kernel's contract, the kernel and baseline acceptance. The layer the kernel is to sit in, which defines, releases and serves metrics, is described in [Semantic layer design](semantic-layer.md). Implemented behaviour is recorded in `openspec/specs/`.

**What "the kernel" is in the code.** Four crates make the pure function: `pp-cube-model` (contract types, loading, validation), `pp-cube-dialect`, `pp-cube-adapter` and `pp-cube-compile` (the facade). `pp-cube-service` hosts it behind gRPC and adds metadata by identifier, model versions and the model store. Where this document says the kernel validates or answers metadata, it means those crates together; [Engine kernel design](engine-kernel.md), 5.1 and 5.3, draws the line.

## What changed in 0.6

0.5 wrote the semantic layer's metric service and execution component as the kernel's caller, in the present tense. They are designed and not built. This edition says "is to" where 0.5 said "is", and names who calls the kernel today: the Java and Python clients, the back ends of the example, and the integration kit. Of the semantic layer, two libraries exist, the meta-model and projection; the kernel's own content is unchanged.

## What changed in 0.5

Two things changed. The project's scope widened on 2026-12-01 from a compile kernel to the whole metric semantic layer, which changes what is to call the kernel but not the kernel. And 0.4 was written before the kernel existed: what it called unverified or planned has since been built and measured.

| Change | Where |
| --- | --- |
| The caller of the kernel is to be the semantic layer's metric service, in the same project | Chapters 0, 1, 4; kernel design 5.1, 7 |
| Concepts Cube does not have are carried by the layer above, not by the kernel contract | 3.7; kernel design 6.10 |
| The model bundle is to be projected from released semantic assets and must be a valid Cube model | Chapter 4 |
| Both baseline levels are delivered on three engines | Chapters 0, 2, 3.4, 3.6, 3.7; kernel design 6.2, 6.3, 8 |
| A `one_to_many` join, from a dimension's dataset to a fact, is the next level of the baseline, on Presto and Doris | 3.2, 3.5, 3.7; kernel design 6.2, 8 |
| What the dependency on upstream Cube covers, and what to check when the pin moves | Kernel design 6.9, 6.10 |

## 0 Conclusions first

1. **The kernel is what it was; what surrounds it changed.** It is still a pure function from model, query and compile context to SQL and parameters. Its caller is to be the metric service of the semantic layer in the same project; until that is built, it is called through its clients, and a caller does what the semantic layer will do.
2. **The kernel's contract is Cube's model format and query format.** The baseline narrows them and does not extend them. A concept Cube does not have, such as a business metric or a dimension shared across datasets, lives in the layer above and is projected to a valid Cube model. Projection exists and is executed: Cube Core loads a projected model as its own.
3. **The Rust kernel is "the upstream planner as it is, plus our own adapter layer".** This route is built: both baseline levels are delivered on three engines, `vendor/` is read-only and no upstream line is changed.
4. **The adapter is this project's own.** 0.4 planned to copy upstream's test fixtures and rework them. That was not done; the fixtures served as a reference for how the interfaces are used, and the repository holds no file copied from upstream.
5. **Both baseline levels are delivered, and a third is begun.** Of one hundred and one shared execution cases, Presto 0.296 and Doris 2.1.8 execute all; Druid 26.0 executes ninety-two and refuses the other nine by name: three ungrouped queries, one that gives a zero where a filtered sum has no value, which Druid's planner drops, and the five that need a `one_to_many` join.
6. **Agreement with Cube Core is "equal, or better with evidence".** On Presto the SQL of all one hundred and one cases equals Cube Core 1.8.28 but for its default row limit. On Druid sixty-one are equal; Cube Core refuses three and writes SQL Druid rejects for twenty-eight. Those twenty-eight are the kernel's own, and every run checks the claim against Cube Core and Druid.
7. **The kernel compiles and does not execute.** Execution is designed to be in this project, in the semantic layer's execution component, never in the kernel. It is not built: today a caller executes the SQL, as the example and the integration kit do.

## 1 Order and scope

### 1.1 Steps

| Step | Content | State |
| --- | --- | --- |
| 1. Fix the contract | Take Cube's data model and query format as given; mark out the baseline | Done (chapters 3, 4) |
| 2. Design the crates | Bring in the upstream planner; design the adapter, dialect, facade and service | Done (kernel design 5–7) |
| 3. Build the baseline | Only what Cube clearly supports, compared against Cube Core | B0 and B1 done (kernel design 8) |

What the baseline contract cannot express is carried by the semantic layer above the kernel. The kernel contract is not changed for it.

### 1.2 Scope

**In scope**: the kernel's contract; the compile kernel (model + query → SQL + parameters); validation of Cube models; metadata by identifier; the kernel's interface to the rest of the semantic layer; the dependency on upstream and how it is upgraded.

**Out of scope here**, described in [Semantic layer design](semantic-layer.md):

- The semantic meta-model, its validation, change units, release and snapshots.
- Permission enforcement, implementation choice, execution and the execution basis.
- Search and context for agents, which belong to a separate context service.

**Still not used**: Cube's Node-layer features: API gateway, query orchestration, caching, pre-aggregation builds, Cube Store.

### 1.3 Decided against, or deferred

| Idea | Decision |
| --- | --- |
| Our own semantic IR, relational IR and dialect writers | Not done; the upstream planner does this |
| The kernel executing queries, holding credentials, handling results | Not done. Execution belongs to the semantic layer's execution component, which is designed and not built; the kernel does no IO and holds no credential |
| An independent validator of generated SQL; a record of where each condition came from | The record belongs to the execution basis in the semantic layer; the kernel does not distinguish conditions |
| Refusing SQL text at run time; fully typed expressions | Deferred. As in Cube, a member expression is SQL text in the dialect of its data source |
| Half-open time ranges; fixed-point post-processing | Not done. Time ranges follow Cube's semantics (3.6) |

## 2 Verified facts

These historical measurements are carried over from the source design, on macOS x86_64 with stable Rust. They were not rerun while preparing this public edition.

| Finding | How it was verified |
| --- | --- |
| The planner's own tests do not need Node | `cubesqlplanner` compiled alone and its unit tests run: 2006 passed, 0 failed, 11 ignored |
| An external crate can drive the planner through public interfaces only | A new standalone binary crate, with the upstream fixture sources included by path and one extra dependency (`petgraph`), compiled and generated SQL |
| The resulting binary does not depend on Node | It links only system libraries, has no unresolved N-API symbols, and runs with an empty environment |
| B0 queries produce flat SQL | Six queries against a demonstration model; three are shown in appendix A of the [kernel design](engine-kernel.md) |
| The SQL for filtered measures, ratios, many-to-one joins and filters has the expected shape | Same runs: a filtered measure is `sum(CASE WHEN … END)`; a ratio divides after aggregating; a join is a `LEFT JOIN`; top-level filters are joined by `AND`, and an "or" group is one conjunct as a whole |
| Output is stable for the same input | The six queries gave byte-identical output across four separate process runs |
| The planner is not thread-safe | `Rc` appears 2102 times in its source, `Arc` 0 times |
| A dialect is data plus a few functions | The planner requests 64 templates by name; the templates are in Cube's JavaScript code: about 162 entries in the base set, 28 overridden for Presto, 21 for MySQL, 6 for Druid |
| The upstream fixtures are a Cube YAML model loader | About 10,000 lines of interface implementation, about 2,000 of them YAML loading, reading Cube's YAML model format |

The findings above are from before the kernel was built and are kept as the basis of the route.

**Measured since, and run continuously by the repository's checks**:

| Finding | How it is verified |
| --- | --- |
| The dialect templates work on three engines | One hundred and one shared execution cases are compiled live and executed on disposable Presto 0.296, Doris 2.1.8 and Druid 26.0.0, and compared row by row with expected results |
| Output agrees with Cube Core | The same model and query go to Cube Core 1.8.28, the release of the pinned commit. On Presto, SQL and parameters are equal for all one hundred and one cases but for the `LIMIT 10000` Cube's API layer adds |
| On Druid the kernel can do more than Cube Core | Cube Core refuses three cases and writes SQL Druid rejects for twenty-eight. A case states the relation, and the check verifies it every run (kernel design 6.3) |
| It builds on Linux and aarch64 | The whole test suite, goldens included, runs on aarch64; the image is built for amd64 and arm64 |
| Output is deterministic | Every golden case is compiled by several processes and compared |
| A domain scenario works | A property-insurance model of nine cubes and two views: of thirty-three business questions twenty-six compile, fifteen of them executed on the engines |

**Still not verified**:

- Execution on real clusters with real models. A kit and a guide for testing by hand exist; the test has not been run.
- Plans and timings on production-sized data.
- The cost of moving the upstream pin, which has not moved (kernel design 6.9).
- Load and soak.

## 3 Contract baseline

### 3.1 Sources of the contract

- **Model contract**: Cube's data model, in YAML or equivalent JSON. Field names, values and semantics follow the Cube documentation ([cubes](https://docs.cube.dev/reference/data-modeling/cube), [measures](https://docs.cube.dev/reference/data-modeling/measures), [dimensions](https://docs.cube.dev/reference/data-modeling/dimensions), [joins](https://docs.cube.dev/reference/data-modeling/joins), [segments](https://docs.cube.dev/reference/data-modeling/segments)).
- **Query contract**: Cube's REST query format ([query format](https://docs.cube.dev/reference/core-data-apis/rest-api/query-format)).
- **Behaviour contract**: what the planner at the pinned commit actually outputs for those inputs. Where documentation and implementation disagree, the pinned commit's behaviour wins and the difference is recorded.

### 3.2 Model contract (baseline fields)

**cube**

| Field | Baseline | Notes |
| --- | --- | --- |
| `name` | Required | Stable identifier |
| `sql_table` | One of `sql_table`, `sql` | Preferred: points straight at a physical table |
| `sql` | One of `sql_table`, `sql` | Row-level queries only; see 3.5 |
| `data_source` | Required | A cube belongs to exactly one data source, which decides the dialect |
| `sql_alias`, `title`, `description`, `public`, `meta` | Optional | `meta` is kept as it is; the kernel does not interpret it |
| `joins`, `dimensions`, `measures`, `segments` | See below | |

**dimension**

| Field | Baseline | Notes |
| --- | --- | --- |
| `name`, `sql`, `type` | Required | `type`: `string`, `number`, `boolean`, `time` |
| `primary_key` | Required on every cube that takes part in a join | Cube uses the primary key to avoid double counting caused by joins |
| `title`, `description`, `public`, `meta` | Optional | |

**measure**

| Field | Baseline | Notes |
| --- | --- | --- |
| `name`, `type` | Required | `type`: `count`, `count_distinct`, `sum`, `avg`, `min`, `max`, `number` |
| `sql` | May be omitted for `count` | Aggregating types hold the unaggregated expression; `number` holds a formula over other measures, such as `{amount} / NULLIF({order_count}, 0)` |
| `filters` | Optional | A filtered measure: each entry is one `sql` condition |
| `title`, `description`, `public`, `meta`, `format` | Optional | |

**join**

| Field | Baseline | Notes |
| --- | --- | --- |
| `name` | Required | The target cube |
| `relationship` | Required | `many_to_one`, `one_to_one`, and `one_to_many`, which is admitted on Presto and Doris only |
| `sql` | Required | The join condition, such as `{CUBE}.store_cd = {dim_store.store_cd}` |

Two of Cube's rules about joins are kept as they are: every join produces a `LEFT JOIN`, and there is at most one join between a pair of cubes.

**segment**: `name`, `sql`. A predefined filter condition, referenced by name in a query.

**Member reference syntax**: `{CUBE}.column`, `{member_of_this_cube}`, `{other_cube.member}`.

### 3.3 Query contract (baseline fields)

| Field | Baseline | Notes |
| --- | --- | --- |
| `measures`, `dimensions`, `segments` | Supported | A member is written `cube_name.member_name` |
| `filters` | Supported | Leaf: `member`, `operator`, `values`; leaves can be grouped with `and` and `or`. Top-level entries are joined by "and" |
| `timeDimensions` | Supported | `dimension`, `dateRange` (absolute dates), `granularity` (`day`, `week`, `month`, `quarter`, `year`) |
| `order`, `limit`, `offset` | Supported | |
| `timezone` | Supported | Affects conversion of time dimensions |

Filter operators: `equals`, `notEquals`, `contains`, `notContains`, `startsWith`, `notStartsWith`, `endsWith`, `notEndsWith`, `gt`, `gte`, `lt`, `lte`, `set`, `notSet`, `inDateRange`, `notInDateRange`, `beforeDate`, `beforeOrOnDate`, `afterDate`, `afterOrOnDate`.

The baseline does not accept relative dates such as "last month". A relative period is resolved to absolute dates before the kernel is called: by the metric service as designed, by the caller today.

### 3.4 Compile result contract

| Content | Notes |
| --- | --- |
| `sql` | One statement in the target dialect. A query over one fact is one flat `SELECT`; several facts, a sum over rows a join repeats, a rolling window or a time shift begin with `WITH` |
| `params` | Parameters in placeholder order, **typed**: text, number, boolean, null. The executor binds them; they are never spliced into the SQL |
| `columns` | Output columns: alias, the member it stands for, type; a time column carries its granularity |
| `session_properties` | Engine session settings the SQL needs; the executor applies every one. On Presto a query with an offset needs `offset_clause_enabled=true`; every Druid result carries `useApproximateCountDistinct=false` |
| `fingerprint` | A digest of the model content, the query, dialect, time zone, security filters, kernel version and pinned upstream commit; not the request id |
| `used_cubes` | The cubes, their data sources and physical tables this compilation used, for the execution basis |

Typed parameters, session properties and data sources are additions since 0.4. The fields are defined in `crates/pp-cube-service/proto/engine.proto`.

### 3.5 Constraints inside the baseline

These constraints only narrow what Cube allows. A baseline model is still a valid Cube model and can be given to Cube Core unchanged.

| Constraint | Reason |
| --- | --- |
| Prefer `sql_table` | The generated SQL references the table directly, with no extra subquery |
| `sql` allows only `SELECT columns FROM one_table WHERE row_condition`: no aggregation, `DISTINCT`, window functions or joins | The Cube documentation requires a cube's query to return a plain table without aggregation; a join is declared as a join |
| A filter every query on a dataset must carry is written in the `WHERE` of the cube's `sql` | Cube supports this natively, no extra mechanism is needed, and a query cannot get around it; the cost is one more subquery level |
| Joins are `many_to_one`, `one_to_one` or `one_to_many`, and both ends have a primary key | A join repeats the rows of the cube on its one side, and a measure of a repeated cube is aggregated over its distinct keys. A `one_to_many` join starts at a dimension's dataset: its rows are the dimension's, so a fact row without a dimension row is not read (kernel design, appendix A, Q2) |
| Aggregation appears only in measures | Same reason |
| A member expression references only columns of its own cube and declared members | Makes validation possible |
| No fields beyond those in 3.2 | A feature outside the baseline is rejected at validation, not silently ignored |

### 3.6 Cube behaviour that is accepted

The baseline follows Cube's behaviour on these points:

- **A time range is a closed interval.** `dateRange: ["2026-10-01", "2026-10-31"]` produces `>= start AND <= end`, with the end extended to `23:59:59.999`.
- **A member expression is dialect SQL.** The expression text goes into the generated SQL as it is, so it is written in the dialect of its data source. When the same logical data has one physical source on each of two engines, the baseline models it as two cubes.
- **Row-level access arrives as filters.** The caller (the metric service, as designed) turns row-level scope into filters on dimensions and passes them as the security filters of the compile context; the kernel places them at the top level. Top-level filters are joined by "and"; an "or" group has been observed not to wrap other top-level entries (kernel design, appendix A, Q6).
- **No record of where a condition came from.** The generated SQL does not distinguish a condition that came from access rules from one the user asked for; the execution basis in the semantic layer records what was passed in.
- **Default ordering is the planner's.** A query that needs a definite order states `order`.

Where the kernel differs from Cube on purpose, as the guide lists for callers:

- **No default row limit.** Cube's API layer adds `LIMIT 10000` to a query without a limit. That is the Node layer's doing, not the planner's, and the kernel adds none.
- **It refuses some queries Cube compiles**, by name: a filter on a count over rows a join repeats; a rolling or shifted measure over rows a join repeats; a rolling or shifted measure without a time dimension; intervals in weeks or quarters on Presto; a rolling range that does not start at the start of a period; a `one_to_many` join on Druid.
- **On Druid it compiles some queries Cube does not** (kernel design 6.3).

### 3.7 Baseline levels (as implemented)

| Level | Features | Presto 0.296 | Doris 2.1.8 | Druid 26.0 |
| --- | --- | --- | --- | --- |
| **B0** | Single-cube aggregates; filtered measures; `number` formulas | Delivered | Delivered | Delivered; a formula that gives another value where a filtered sum has none is **refused**: Druid's planner drops it |
| **B0** | Dimensions and filters through `many_to_one` and `one_to_one` joins; every filter operator; segments; time range and granularity; order and paging | Delivered | Delivered | Delivered |
| **B1** | Measures of several cubes; sums over rows a join repeats | Delivered | Delivered | Delivered, written differently from Cube |
| **B1** | `time_shift` | Delivered; weeks and quarters refused | Delivered | Delivered; weeks and quarters refused |
| **B1** | `rolling_window`, including `to_date` | Delivered; rolling by week or quarter refused | Delivered; needs a date range | Delivered; needs a date range; written differently from Cube |
| **B1** | Views | Delivered | Delivered | Delivered |
| **B1** | Detail queries (`ungrouped`) | Delivered | Delivered | **Refused**: a Druid scan orders by time only |
| **B1** | `count_distinct_approx` | Delivered | Delivered | Delivered; Cube's Druid dialect has none |
| **B1** | Declared granularities | Delivered; an offset in weeks or quarters refused | Delivered | Delivered; same refusal |
| **B2** | A `one_to_many` join from a dimension's dataset to a fact; measures over the rows it repeats | Delivered | Delivered | **Refused**: the fact stands on the right of the join, which Druid has not been run at size with |
| Not done | Calendar cubes; `compareDateRange`; relative dates; granularities finer than a day | — | — | — |
| Outside the baseline | Pre-aggregations, access policies and masking, `case`, geo types, subquery dimensions, hierarchies | Cube supports them; not used | | |
| Carried above | Business metrics, shared dimensions, the time member of a metric, additivity, structured filters on measures, mandatory filters, several implementations of one metric | Cube has none; the semantic layer carries them and projects to a valid Cube model | | |

- 0.4 listed multi-stage calculations outside the baseline. A shifted measure is written `multi_stage: true` with `time_shift`, which is how the planner implements a time shift, and is inside the baseline; other multi-stage uses are not.
- `compareDateRange` and relative dates are handled by Cube's Node layer and the planner offers neither. When needed, whoever calls splits the request into several compilations, or resolves dates first; that is the metric service's work as designed.

## 4 Carriers of the contract

| Carrier | Format | Produced by | Consumed by |
| --- | --- | --- | --- |
| Model bundle (the Cube model in a release snapshot) | Cube model files, one cube or view a file, with a manifest and a digest | As designed, the release plane of the semantic layer, by **projection** from approved assets. Today, written by hand; projection exists as a library and nothing writes its result to a store | The kernel |
| Query | Cube query JSON | As designed, the metric service, from a structured query. Today, the caller | The kernel |
| Compile context | Dialect, time zone, row-level security filters, request id | As designed, the metric service. Today, the caller | The kernel |
| Compile result | 3.4 | The kernel | As designed, the metric service, which hands it to the execution component. Today, the caller, which executes the SQL |

In 0.4 the other party in every row was an external caller. It is to be a component of the same project; until it is built, it still is a caller outside the workspace: a client library, with the example's back ends and the integration kit as its users. The carriers are unchanged.

- A model bundle is immutable and replaced as a whole by version. It is stored in an object-storage repository or a directory, laid out by business line, with the manifest written last; service replicas read it and follow it. This is implemented. A model also reaches the service from a file named at start, and through `PublishModel` where that is switched on.
- **Projection must produce a valid Cube model.** This is a hard constraint. Only then can the same model go to Cube Core for comparison at any time, and only then can a difference after an upstream upgrade be attributed to one side. If a concept of the layer above cannot be projected to a valid Cube model, the projection rule changes, not the kernel contract.

The kernel structure, crate design, acceptance criteria and measured SQL continue in [the kernel design](engine-kernel.md).
