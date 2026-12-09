# Semantic layer design

| Item | Value |
| --- | --- |
| Version | 0.31, public edition |
| Date | 2026-12-09 |
| Status | Scope decided by the owner on 2026-12-01. A design: what exists is said where it is described, as "as built" or "exists", and summed up in 8.1 and chapter 9. Everything else is not built |
| Scope | The whole metric semantic layer: defining logical datasets, dimensions and metrics, releasing them, and serving metrics |
| Companion documents | [Engine design](engine-design.md) and [Engine kernel design](engine-kernel.md), which describe the compile kernel this layer is built around |

This document widens the scope of the project. Until now it was a compile kernel: a Cube model, a query and a compile context in; SQL and parameters out. The owner decided that the project takes on the whole metric semantic layer, with the kernel as one step inside it. This is a design, not evidence of implemented support. Implemented behaviour is recorded in `openspec/specs/`.

## 0 Conclusions first

1. **One chain, in one project.** Dimension → logical dataset → analysis view → business metric → technical metric → release → metric service.
2. **People and agents author through the same path.** One contract, one validator, one kind of change. An agent may draft and validate; a person approves and releases.
3. **Serving is deterministic.** The metric service calls no generative model. Resolution by identifier, permission enforcement, planning, compilation and execution follow program rules.
4. **The compile kernel is kept as it is.** It stays a pure function that compiles and never executes. Everything new is built above it and depends on it, never the other way.
5. **Retrieval for agents is not here.** A separate context service owns terms, analysis scenarios, search and context for question-answering agents. This layer projects its released content into it, one way, and serves by stable identifier.
6. **Built as a new system.** Existing data and existing models are not a design input. A synchronizing converter for them is the last piece of work, not the first.

## 1 Scope and boundaries

### 1.1 What the layer takes on

- The authoritative definition of five kinds of asset: dimensions, logical datasets, analysis views, business metrics, technical metrics.
- Authoring for people and for agents: drafts, validation, change units, difference and impact.
- Release: admission checks, evaluation, immutable snapshots, switching and rollback as a whole.
- Serving: reading a definition by identifier, checking and planning a structured query, enforcing permissions, compiling, pushing down to the engine, and recording the basis of every result.
- Projecting released content to the context service.

### 1.2 What stays elsewhere

| Responsibility | Owner |
| --- | --- |
| Terms, analysis scenarios, asset search, context packs, the tools question-answering agents call | The context service |
| Understanding natural language, conversation, orchestration, writing answers | Agents |
| Authenticating a person | An identity provider; this layer trusts its assertion of who a person is and which groups they are in |
| Master data; production data-quality checks | External systems; this layer reads their results |
| Storing and computing data | The engines: Presto, Apache Doris, Apache Druid |
| Calling a generative model to draft an asset | An authoring agent; this layer gives it tools and embeds no model |

### 1.3 The boundary with the context service

```mermaid
flowchart TB
  QA["Question-answering agents"] --> CS["Context service<br/>terms · scenarios · search · context"]
  CS -->|"structured query + the asker's credential"| SV
  BI["BI and business systems"] -->|"structured query"| SV
  AU["People · authoring agent"] -->|"change units"| AT

  subgraph SL["Metric semantic layer (this project)"]
    AT["Authoring"] --> RL["Release"]
    RL -->|"snapshot"| SV["Metric service"]
  end

  RL -.->|"projection, one way"| CS
  SV -->|"SQL · bound parameters"| EN[("Engines")]
```

Three rules:

- **Projection is one way and can be rebuilt.** After a release succeeds, the layer pushes names, definition summaries, references, available dimensions and the snapshot digest, taken from the released semantic assets and not from the Cube model (4.3). The context service switches its own generation only after it has checked what it received. The authoritative definitions stay here.
- **A rule is implemented once.** Whatever depends on join cardinality, coverage or additivity (choosing an implementation, resolving the dimensions available to a query) is decided in this layer. The context service shows the projected result and does not compute it again.
- **One way to write, more than one author.** Every write is a change unit submitted through the authoring interface. People and the authoring agent are both callers. Drafting with a model, wherever it is offered in a user interface, calls the authoring agent; the layer does not embed a second drafting service.

### 1.4 What consistency is promised

One number for one business metric is promised for what leaves through the metric service, and only for that. A report that queries an engine directly, or computes in its own tool, is outside the promise.

Inside it, a caller cannot change what a metric means: the time member is fixed by the technical metric, the dimensions are those its view offers and it supports, and a measure that is not additive is not summed. A caller chooses dimensions, a period and filters, never the logic.

## 2 Principles

| # | Principle | Why |
| --- | --- | --- |
| 1 | The contract comes before generation | An agent can only draft what can be checked |
| 2 | People and agents share one path | Either can pick up the other's work |
| 3 | Agents draft, people approve | Responsibility is not handed to a model |
| 4 | Serving is deterministic | The same request gives the same answer |
| 5 | Evidence travels with the work | A candidate carries its sources; a number carries its basis |
| 6 | A definition is text | It can be compared, reviewed and rolled back |
| 7 | One definition, several engines | Business meaning does not change with storage |
| 8 | What cannot be shown correct is refused | No answer is better than a wrong one |
| 9 | One model is authored, the rest is generated | The semantic model is the authority. The Cube model and the binding file are made from it by a release, never edited and never read back |

## 3 Product structure

Three planes, five kinds of asset. The planes are how the product divides; 8.1 lists the components that carry them, and 8.3 how they are deployed.

| Plane | Does | Reads | Writes |
| --- | --- | --- | --- |
| Authoring | Context for drafting, drafts, three-tier validation, change units, difference and impact | Released assets, physical metadata, profiles | Drafts and change units |
| Release | Review by role, admission, evaluation, snapshot, switching, rollback, projection | Approved change units | Snapshots, release records |
| Metric service | Read by identifier, check and plan, enforce permissions, compile, execute, record the basis | Snapshots only | Execution records |

Dependencies run one way: the service reads released assets; assets change only through authoring and release. No entry can change what is in effect without validation and approval.

### 3.1 The chain

| Step | Defines | Must pass | Responsible | An agent may |
| --- | --- | --- | --- | --- |
| 1 Physical metadata | Tables, columns, keys; profiles: row counts, null rates, cardinality | Connection and permission; sensitivity classes | Data engineer | Read and summarize |
| 2 Dimension | Categorical, entity or time; its values listed or governed as master data; attributes; a parent for a hierarchy | Complete value list; hierarchy cardinality holds | Business owner approves | Propose candidates with sources |
| 3 Logical dataset | Grain and unique key; measures with aggregation and additivity; mapping of fields to dimensions; joins with cardinality; mandatory filters | Key unique in the data; cardinality holds; compiles and dry-runs | Data engineer | Draft from structure and profile; repair from errors |
| 4 Analysis view | A root dataset; the join paths taken from it; the measures and fields taken along each path; the dimension each field stands for | Every path exists; a dimension is reached by one path only | Data engineer | Draft from the datasets and their joins |
| 5 Business metric | A dictionary entry: name, definition and formula in words, unit and precision, owner, synonyms; no physical source and nothing to parse | Complete; a reviewer finds no duplicate | Business owner approves | Draft from documents and existing reports; point out entries that look alike |
| 6 Technical metric | The implementation of one business metric on a view: an expression over the view's measures, with filters and shifts in time; a profile; coverage | Reconciles with a baseline; where it is not the only implementation, its differences are confirmed and it reconciles with the primary one | Technical owner | Draft from the definition and the view's measures; reconcile |
| 7 Release | Admission, evaluation, snapshot of the dependency closure | Every admission check passes, or is not applicable with a reason | Release approver | Gather results; cannot approve |
| 8 Metric service | Read, compute, dimension values, execution basis | Permissions, additivity and time alignment on every request | Operations | Call it through the context service |

The order of generation is the order of reference: dimension, dataset, analysis view, business metric, technical metric. A missing dependency is reported; it is never created implicitly.

## 4 Semantic object model

Two layers. The business layer says what a thing is and how it is calculated. The data layer says where the data is and how to get it. The business layer never references a physical source.

| Asset | Layer | Content | References |
| --- | --- | --- | --- |
| Dimension | Business | Type (categorical, entity, time), data type, values or master data, attributes, parent | Another dimension as parent |
| Business metric | Business | A dictionary entry: definition and formula in words, unit, owner | Nothing |
| Logical dataset | Data | Grain, measures, field mapping, joins, mandatory filters, query limits | Dimensions |
| Analysis view | Data | A root dataset, join paths, the measures and fields taken along each, the dimension each field stands for | Datasets, dimensions |
| Technical metric | Data | An expression over measures of a view, with filters and shifts in time; a profile; coverage | One business metric, one or more views, other technical metrics |

Business metrics and dimensions are a layer above the kernel, reused across datasets and engines. They are not added to the kernel's contract.

**The two kinds of metric are decoupled.** A business metric is the dictionary: what the business means, in words a business owner can maintain. A technical metric is an implementation of a dictionary entry, written by someone who knows the data. Nothing in the form of one shows the other; they are tied by one declared field. One file an asset, in the asset repository: `dimensions/`, `datasets/`, `views/`, `metrics/`, `technical-metrics/`. Every asset carries its `id` and a `version`, a whole number its author raises with a change. A sixth directory, `baselines/`, holds no definition: expected values that implementations are reconciled with (4.5).

### 4.1 The business metric is a dictionary entry

```yaml
id: indemnity_severity
version: 2
name: Indemnity severity
definition: Indemnity paid in the period, without claim expenses, divided by the claims reported.
formula: indemnity paid ÷ claims reported        # words; not parsed
unit: currency
precision: 2
owner: claims-analytics
synonyms: [average indemnity per claim]
```

Only `unit` and `precision` are structure, for display. There are no terms, no types and no list of dimensions: which dimensions a metric can be seen by is a fact about its implementations.

What this gives up, said plainly:

- **No program can show that a technical metric computes what the entry says.** Review by the owners and reconciliation with a baseline are the two safeguards, and reconciliation is a condition of release, not a recommendation (5.4).
- **A duplicate entry cannot be detected exactly.** Names, synonyms and a reviewer find it; a search in the context service may hint.
- **The words and an implementation can drift.** A technical metric pins the version of its entry; a new version marks its implementations for review.

### 4.2 The technical metric

A technical metric is configured on the measures of a view. How much it has to say depends on what the measures already contain: a filter may be inside a measure, or stated here.

```yaml
id: tm_indemnity_severity
version: 1
implements: { metric: indemnity_severity, version: 2 }
label: Indemnity severity, from payments
view: claims_overview
type: ratio
numerator:
  name: paid_amount
  filter:                                   # logic the measure does not carry
    - { member: payment_type, operator: equals, values: [INDEMNITY] }
denominator: claim_count
agg_time_dimension: paid_at
profile: { grain: detail, freshness: daily, exactness: exact, role: primary }
coverage: { from: 2024-01-01 }
priority: 10
baseline: { source: finance_monthly_2026, tolerance: 0.005 }
```

The view would take in `payment_type` for this. Written on the measure `indemnity_paid`, which carries that filter itself, the same metric is `numerator: indemnity_paid`.

```yaml
id: tm_paid_growth_annual
version: 1
implements: { metric: paid_growth_annual, version: 1 }
view: claims_overview
type: derived
expr: (paid - paid_prior) / paid_prior
inputs:
  - { name: paid_amount, alias: paid }
  - { name: paid_amount, alias: paid_prior, offset_window: 1 year }
agg_time_dimension: paid_at
profile: { grain: detail, freshness: daily, exactness: exact, role: primary }
```

| `type` | Says | Keys |
| --- | --- | --- |
| `simple` | One measure, possibly filtered | `input` |
| `ratio` | One input divided by another; a zero denominator gives null | `numerator`, `denominator` |
| `derived` | Arithmetic on inputs | `expr`, `inputs` |
| `cumulative` | An input accumulated over time | `input`, and `window` or `grain_to_date` |

An input is a name, or `name` with `alias`, `filter`, `offset_window` and `fill_nulls_with`. The name is a measure of the view or another technical metric, which is how an implementation is reused; reuse is a choice, not a classification. `expr` has a closed grammar: aliases, `+ - * /`, parentheses, numbers. A filter is the kernel's query filter: a member of the view, an operator, values. **There is no SQL anywhere in a technical metric.**

**An input that counts as zero.** Where an input has no value, a calculation on it has none: a difference with one side missing is empty. An input may say otherwise with `fill_nulls_with: 0`. Zero is the only value it may name; it is written on the input, never for a whole metric; and a denominator may not carry it, since a ratio over nothing is not a ratio over zero. It acts where there is a row and the input has no value in it, as when two facts are merged and one has nothing for a key; where no fact has a row there is still no row. It changes what the metric means, so it is part of the effective definition, where the input reads `… or 0`, and a difference of logic (4.5).

As built, for a metric on one view. The key is where there is a calculation for the zero to keep: on an input of a derived metric and on the numerator of a ratio. A simple and a cumulative metric are their input, so there the key does not exist, as it does not on a denominator; the JSON Schema says the same, so a form and a model are not offered it. The input may be filtered, shifted in time or another technical metric. This is narrower than "never on a denominator" as it was decided, and was chosen while building: the zero has nothing to do where nothing is calculated.

**On Druid one shape is refused.** Druid 26 takes a sum of the rows a condition admits, as Cube writes it, for one that always has a value, and drops a `COALESCE` around it: the statement runs and gives no value where the zero should be. Only a sum is treated so; a maximum, a minimum, an average and an input shifted in time keep their zero. Writing the zero another way does not help. So for Druid the kernel refuses, by name, a statement that gives another value where a filtered sum has none, and hands no SQL over (kernel design, the dialect's declared refusals). An implementation on a Druid data source whose input is a filtered sum that counts as zero is therefore not answered there, and its dry run is in the report of the data checks as not run, with that reason. Presto and Doris answer it.

Tier 1 of validation (5.4) checks what the document shows by itself: the keys its `type` has; that `expr` parses, names only declared aliases and uses each input; that a cumulative metric has `window` or `grain_to_date` and not both; that an approximate implementation states its tolerance. Tier 2 checks what needs other assets: every name resolves; a filter's member is in the view; the time member is one of the view's; an input that is not additive is not accumulated or summed.

In the meta-model as built, a technical metric names one view. One whose inputs sit in several views (4.3) cannot be written yet. As decided, each of its inputs names its view and the time member it is counted by in that view; the inputs are obtained by one query (4.3).

**The vocabulary is dbt's, where it fits.** The metric specification of dbt's semantic layer, as of its version 1.12, has the same shape: a metric over inputs, with an expression, filters on inputs, an offset in time and a cumulative window. Its words are used so that the form is familiar to people and to models. It is not a compatibility promise: that specification changed its structure between two versions, and this layer already holds one hard constraint towards an upstream, Cube's.

| | dbt, from 1.12 | Here |
| --- | --- | --- |
| Same words | `type` (`simple`, `ratio`, `derived`, `cumulative`), `expr`, `numerator`, `denominator`, `alias`, `filter`, `offset_window`, `window`, `grain_to_date`, `agg_time_dimension`, `label`, `description` | The same |
| Inputs | Other metrics; a `simple` metric states `agg` and a column | Measures of a view, or technical metrics; aggregation stays in the dataset's measure, so there is no `agg` and no column. Hence `inputs`, not `input_metrics` |
| Filter | A SQL fragment with templates | Structure: member, operator, values. It is deterministic, cannot inject, and can be compared (4.5) |
| Narrowed | `fill_nulls_with` with any value, on a metric | `fill_nulls_with: 0` only, on an input, never on a denominator |
| Left out | — | `conversion`, `join_to_timespine`, `period_agg`: the kernel's baseline has nothing to project them to |
| Added | — | `implements`, `view`, `profile`, `coverage`, `priority`, `baseline`, `deviation`, as fields of their own |

An unknown key is an error in tier 1, so a key of dbt's that this layer does not have is refused, not ignored.

### 4.3 Projection to the kernel's model

At release, the data layer is projected to the Cube model the kernel compiles. The projection is deterministic and can be rebuilt.

**Two models, one authority.** The semantic model is this layer's own: it is what people and agents write, what is validated, reviewed and governed, and it holds what an organisation needs and Cube has no place for, such as a grain to be proved, the dimension a field stands for, mandatory filters as rules, business metrics, profiles and baselines. The Cube model is what a release compiles it to, for one purpose: the kernel translates a query on it to SQL. With the binding file (4.4), which carries what a Cube model cannot, it is the generated half of a snapshot.

- **It is made at release, not at run time.** A snapshot is immutable and recorded by digest; serving reads it and generates nothing.
- **It is not written and not read back.** Nobody edits a Cube model, and nothing in it flows to a definition. A need the projection cannot meet is met by changing the semantic model or the projection.
- **Nobody has to know it.** Those who define and those who ask work in the semantic model. The generated model can be read, to check or to investigate, and that is all.
- **Whatever describes the definitions is derived from the semantic model.** Lineage, impact, and the content projected to the context service (1.3) are computed from the released semantic assets, as the Cube model is: they are its siblings, not derived from it. The Cube model has lost the business metric, the dimension and the baseline, and it places a technical metric below the view it was defined above, so a graph read from it would be neither complete nor the one that was authored. Since a dataset names its table and columns and a measure is an aggregate of one column, lineage reaches a column without parsing SQL. Which statement produced a number is a different question, answered by the basis of an execution.

| Semantic asset | Cube model |
| --- | --- |
| Logical dataset | A cube: `sql_table`, `data_source`, `joins`; not offered to callers of the metric service |
| Measure | `measures`: `type`, `sql` (that of the field it aggregates), `filters` |
| Field | `dimensions`: `sql`, `type`; a field of the grain is a primary key. The dimension a field stands for is not in the Cube model: it is in the binding file |
| Mandatory filter | The cube's `sql`: the cube selects from its table with the filter, so no query on it, whatever asks, reads a row the filter excludes |
| Analysis view | A view: one `join_path` and its `includes` for each path |
| An input with a `filter` | A generated measure with `filters`, in the cube that owns the measure: the measure's type and SQL, and the filter |
| An input with `offset_window` | A generated measure with `multi_stage` and `time_shift`, in the cube of the time member |
| An input with `fill_nulls_with: 0` | Nothing of its own: the measure of the calculation reads it as `COALESCE(…, 0)` |
| `cumulative` | A generated measure with `rolling_window`: `trailing` for `window`, `to_date` for `grain_to_date` |
| `simple` | A copy of the measure under the metric's name, in the measure's cube, with the input's filter if it has one |
| `ratio`, `derived` on one view | A generated measure of type `number` in the view's root cube |
| Every technical metric | Its measure is added to the view's `includes`; helper measures are in no view |
| A technical metric on several views | No measure; its inputs and expression go to the binding file (4.4) |
| Row-level permission | Never in the model: the compile context's security filters |

**A technical metric is defined above the view and projected below it.** A Cube view takes members in and cannot define a measure, and a measure belongs to a cube. So the release plane resolves each input to its cube member and writes the metric into the view's root cube. The first example gives, in the cube of payments:

```yaml
- name: tm_indemnity_severity__numerator_filtered
  type: sum
  sql: "{CUBE}.paid_amount"
  filters:
    - sql: "{CUBE}.payment_type = 'INDEMNITY'"
- name: tm_indemnity_severity
  type: number
  sql: "{tm_indemnity_severity__numerator_filtered} / NULLIF({claims.claim_count}, 0)"
  meta: { technical_metric: tm_indemnity_severity, business_metric: indemnity_severity, version: 2 }
```

and adds `tm_indemnity_severity` to the `includes` of `claims_overview`. Every one of these shapes exists today as a measure written by hand in the conformance model: a filtered sum, a `number` over measures of two cubes, a shift of a year, a year-to-date window.

What the kernel was asked, on the pinned planner:

| Question | Answer |
| --- | --- |
| Does a `number` measure that wraps a measure with a rolling window compile to the same SQL as the measure itself? | Yes, apart from the column alias |
| Can a view reach two facts? | No. A view has one root, and the baseline has `many_to_one` and `one_to_one` joins only, so a view reaches one fact and what that fact points to |
| Can one measure divide measures of two facts that share only a dimension? | No. The query is refused: no join path connects the cubes |
| Can one query take a measure from each of two views and a dimension they share? | No, refused. Without a dimension it compiles |
| Can one query take a measure from each of two facts' cubes and a dimension they share? | Yes: one aggregate per fact, merged on the dimension |
| Does a generated measure with a filter compile to the same SQL as a measure that carries the filter itself? | Yes, apart from the alias, on the three engines |
| Can a filter name a field of another cube than its measure's? | Yes, when the measure's cube reaches it; the filter brings its joins, also in a query without dimensions |
| Can a ratio shift both a measure and a measure of another cube by a time member of the root? | Yes: each side is aggregated with the time member moved, and the two are merged |
| Can a metric that is shifted or accumulated be asked without a period? | No, refused: it would be computed over all time. The binding file says which metrics need one |

This draws the line. **A technical metric whose inputs sit in one view is one measure of that view**, and filtering, ordering and limiting by it happen in the engine. **A technical metric whose inputs sit in different facts names inputs on several views**; the metric service obtains them at the requested grain and evaluates the expression on the aggregated rows, and it refuses a filter, an order or a limit by that metric that it cannot apply itself.

**How the inputs of such a metric are obtained** (decided, not built): by one query on the cubes behind the views, which the kernel answers with one aggregate for each fact, merged on the dimensions asked for. It is one statement, the engine does the merging, and every input is of the same moment. The other way, a query for each view merged by the service, would read at two moments and merge in memory; it is not taken. What follows:

- All inputs are in one data source. A metric whose inputs are in different data sources is refused in tier 2, until there is a need to answer it.
- Each input is counted by the time member it names in its own view. The inputs are aligned by the granularity the query asks for; a query without a period is refused.
- The binding file gives, for each input, the member of its cube, since the query is not on a view.
- The expression is still evaluated by the service on the merged rows: a measure that divides measures of two facts is refused by the planner. So ordering and limiting by an input happen in the engine, and by the metric itself they do not.

**A join from a dimension's dataset to a fact** (decided, in stages; all three stages are built). The baseline had `many_to_one` and `one_to_one` only, and a view reaches one fact. A `one_to_many` join lets a view rooted in a dimension's dataset reach several facts. Upstream's planner supports it: it knows which cubes such a join repeats, counts by the primary key where rows repeat, and aggregates a sum over rows made distinct by their keys; the kernel already uses that path for a sum over rows repeated through a `many_to_one` join, on the three engines. What it takes here, and what it costs:

- The adapter says which cubes are repeated, and it followed joins one way only. With a `one_to_many` join it follows them both ways: a `many_to_one` join repeats the cube it leads to and every cube beyond it, a `one_to_many` join repeats the cube it starts from and every cube before it. The planner trusts the answer, so a wrong one counts rows twice without a sign; the answer is held, for every tree of five cubes and every relationship on every join, against the pinned planner's own walk.
- Two datasets have one join between them, so a view that uses a `one_to_many` join is rooted in the dimension's dataset. Its rows are then other rows: a fact row without a dimension row is not read, and a dimension row without facts is, with empty measures. That adding a dimension leaves totals as they were holds for a view rooted in a fact, not for this one. That is what declaring the join means, and the product says so where the join is declared.
- The data check of a join key asks about the side that has to be unique, which for `one_to_many` is the side the join starts from. As built: the plan asks the target of a `many_to_one` join, both ends of a `one_to_one` join, and the dataset that declares a `one_to_many` join.
- A calculation over two facts through such a join may be costly: the rows made distinct are found over the dimension joined to both facts. What the kernel writes, run on the engine and read: a measure of the dimension is aggregated over the dimension alone when the query groups by a dimension of the dimension, and each fact is joined to the dimension in a statement of its own; only a fact that a join of the tree repeats is made distinct over that tree. A metric over several facts is therefore still obtained as above, one aggregate for each fact; the `one_to_many` join is for a view that is rooted in a dimension.
- In stages: the kernel on Presto and Doris is built, with four executed cases; Druid is built as well, where the fact comes to stand on the right of a join, and the four cases execute there; the semantic layer is built: a dataset may declare the relationship, the projection writes it as the kernel's `one_to_many`, and the data check asks the side the join starts from. A rolling window or a shift in time on a repeated measure is refused by name, as is a filter on a count of repeated rows.

What the projection as built does not do, and refuses instead of guessing:

- A filter on an input that is calculated from other measures (a ratio, a derived metric, a shifted or accumulated one). A Cube filter belongs to an aggregate; pushing it down into each measure a calculation uses is not built. A filter on a `simple` technical metric is projected, since that is an aggregate. **Decided: it is pushed down, in every case.** The filter goes to every aggregate the calculation uses, which is what the effective definition already says (4.5). On a shifted input it holds for the rows of the period shifted to; on an accumulated input for every row of the window. Where the cube of one of the aggregates does not reach the filter's field, the metric is refused and the aggregate named: the filter has no meaning there. A condition on a time field stays refused. How the planner treats a filter together with a shift or a window on one measure is asked of it by cases, as the table above was, before this is built.
- A filter with an operator other than `equals`, `notEquals`, `gt`, `gte`, `lt`, `lte`, `set` and `notSet`, and a condition on a time field. A text value with a backslash is refused: it would not mean the same on every engine.
- A filter on a field the measure's cube does not reach, and a shift by a time member whose cube does not reach the measure.
- A mandatory filter on a field that is an expression.

`notEquals` keeps rows where the field has no value, as the operator does in a query.

These answers are held as golden cases, and a projected model is executed. A set of assets over the insurance tables of the execution fixtures is projected into the model every execution case is compiled against, and eleven cases on its view run on Presto and Doris, and ten of them on Druid, for every relevant pull request, with expected rows computed by hand: a copied measure, a filtered ratio, a derived metric, a shift of a year, a change on the year, a year to date, a metric built on a metric, a filter across datasets, the derived metric and the change on the year again with an input that counts as zero, and a security filter, all read through a mandatory filter that excludes one row.

Cube Core is given the same model. It loads the projected part as a model of its own, and on Presto its SQL and parameters equal the kernel's for every case. That is the constraint of 4.3, that projection gives a valid Cube model, shown and no longer only required.

Two of the expected values are empty on purpose: a difference where one input has no rows, and a change on a year where there is no year before. A missing input gives no value, unless the input says that it counts as zero (4.2): the two cases that say so give, for the same rows, what was paid where nothing is taken off, and all of it where there is no year before.

Two consequences of using views as Cube means them:

- A view opens all its dimensions to all its measures. That a technical metric supports fewer dimensions than its view has is enforced by tier 2 and by the metric service, not by the kernel. A caller of the compile service that does not go through the metric service is not held to it.
- A view serves both paths of 7.2: metric analysis and table analysis read the same views.

### 4.4 The mapping between business and technical metrics

- **The authority is one field:** `implements` in the technical metric. The direction is technical to business, many to one. A business metric does not list its implementations.
- **The index database** answers the reverse question: the implementations of a business metric, their coverage and state. It can be rebuilt.
- **The snapshot** carries a binding file, `bindings.json`, generated beside the Cube model. The kernel does not read it; the metric service does. For each business metric it lists its technical metrics, and for each of them, as built: the view; the measure member; the member that stands for each dimension; the time member and whether a query needs a period; the data source; the profile, the coverage and the priority. The business metric's name, unit and precision are carried for display. It also carries, for each implementation, its effective definition as text, the differences from the primary implementation as computed, and the deviation as its author states it (4.5). Designed and not in the file yet: several views with the inputs and the expression, for a metric the service evaluates. A release writes the file beside its record (8.2), and it can be read back. It also lists, by id, every dimension an implementation can be asked by, with its name and whether it is a time dimension. Implementations are listed larger priority first. A Cube view cannot rename a member to a dimension's identifier, which is why the correspondence is written here.
- **Trace:** every generated measure carries `meta` with the technical metric, the business metric and its version, so compiled SQL leads back to a definition.
- **Versions:** a technical metric pins the version of the business metric it implements. A new version of the business metric marks its technical metrics for review; admission refuses one that implements a version not released.

### 4.5 Several implementations of one business metric

Neither Cube nor dbt has this as a concept. In dbt a metric has one definition, and a variant is another metric with another name. In Cube the one case of two sources for one measure is a pre-aggregation, and that is generated from the measure's definition, so it cannot disagree in logic. **Implementations written by hand are where one metric gets two meanings**, so the rules are strict.

**One implementation is the default.** A second one needs a reason, and the reason is a difference in its profile.

*The profile*, declared, from closed sets:

| Attribute | Values |
| --- | --- |
| `grain` | `detail`, `aggregated` |
| `freshness` | `realtime`, `intraday`, `daily` |
| `exactness` | `exact`, `approximate` with a tolerance |
| `role` | `primary` (at most one for a version of a business metric), `alternative`, `deprecated` |

Beside the profile, as keys of the technical metric: `coverage`, a period and a scope by dimension values, and `priority`, an integer; the larger is served first.

Derived at release and not written: the engine and data source, the views and datasets, the supported dimensions, and how it is evaluated (one measure in the engine, or by the service).

A profile says where the data is, how fresh, how exact and how fine. It never says what is measured.

*The effective definition*, computed and not written: the technical metric expanded down to the aggregates of datasets. Built as part of the catalogue. For the first example of 4.2 it reads:

```text
sum(claim_payments.paid_amount)[payment_type equals INDEMNITY] / count(claims) by accounting_date
```

It is the calculation, and for each aggregate the dataset, the aggregation and the field, its effective filters (those the measure declares and those every input on the way adds), its shifts in time and its window; and the time the metric is counted by. A metric built on another metric expands to that metric's aggregates, so nothing of the names an author chose is left in it. The two ways of writing that example, the filter on the input or carried by the measure, expand to the same value.

What a filter or the time is about is the **dimension** the field stands for, where it stands for one. Two datasets with fields of other names that stand for one dimension are thereby said to filter by the same thing. A field that stands for no dimension is named with its dataset, and can only equal itself.

A dataset's measure is an aggregate of a field with structured filters, so nothing in an expansion is opaque. A field may be an expression; it is compared by its name.

*Differences from the primary implementation*, computed for each alternative one, in the order of the calculation:

| Kind | Says | A difference of |
| --- | --- | --- |
| `expression` | The calculation has another shape | Logic |
| `measure` | Another aggregation or field of the same dataset | Logic |
| `filter` | A condition one has and the other has not | Logic |
| `offset`, `window` | Another shift in time, another window | Logic |
| `time` | Counted by another time | Logic |
| `fill` | An input that counts as zero where one has no value, and the other does not | Logic |
| `source` | An aggregate of another dataset | Place |

A difference of place is what a second implementation usually is: the same quantity kept in another table. Whether it is the same quantity cannot be told from two definitions; reconciliation tells. Calculations are compared part by part as written: `a + b` and `b + a` differ.

*Rules.* Those of tier 2 are built in the catalogue; reconciliation is tier 3 and is built as a data check (5.4).

| Rule | Consequence |
| --- | --- |
| Several implementations and none of them primary | Refused: there is nothing to compare and reconcile with |
| An alternative with the effective definition, the profile and the coverage of the primary | Refused: a duplicate |
| An alternative that differs from the primary in place only, or not at all | The normal case: the same logic in another place, or with another profile |
| An alternative that differs in logic | An exception. It states the difference in its own words, in `deviation`; without that it is refused, with the computed differences. Both are shown to the reviewer and carried in the binding file |
| A `deviation` where no difference of logic is computed, or on the primary | Refused: the words would say more than the definitions |
| Two implementations whose coverage overlaps | Their priorities differ, so the choice is determined |
| An alternative whose coverage overlaps the primary's | The two are reconciled there by a data check of tier 3. A release requires the report when it is told to (8.2) |

A deprecated implementation serves nothing and is not compared.

*The baseline.* What an implementation is reconciled with is a file of the asset repository, in `baselines/`: expected values of one business metric, copied from an authority such as a published report, each for a period and a slice by dimensions. It defines nothing and is not projected; it is evidence that is reviewed and released with the definitions.

```yaml
id: finance_monthly_2026
version: 1
metric: indemnity_severity
source: Finance monthly report, first quarter of 2026
rows:
  - period: { from: 2026-01-01, to: 2026-03-31 }
    where: { line_of_business: MOTOR }
    value: 2250
  - period: { from: 2026-01-01, to: 2026-03-31 }
    value: 1875
```

A slice is stated by dimensions, never by fields, so one baseline serves every implementation of the metric. A technical metric names a baseline in `baseline.source` and gives a tolerance, a fraction of the expected value. Tier 2 holds that the baseline exists and is of the business metric the technical metric implements, that the view has a field for every dimension the baseline is sliced by, and that at least one of its values lies within what the implementation covers. Comparing the numbers is reconciliation, tier 3.

An implementation on aggregated data should, in time, be generated from the definition the way a pre-aggregation is, not written a second time; that is part of P4.

## 5 Authoring by people and agents

### 5.1 The change unit

A change unit is the only way to write. It holds every object one modification touches, the difference, the evidence and the validation results. A draft is never visible to search or to the metric service.

A candidate carries more than a released asset does: a source for each field, a confidence, open questions for the reviewer, the generator and model version, and the version of the contract it was written against.

### 5.2 Limits by action, not by identity

| Actor | read | draft | validate | approve | release | grant |
| --- | --- | --- | --- | --- | --- | --- |
| Authoring agent | yes | yes | yes | — | — | — |
| Operations agent | yes | yes (proposals only) | yes | — | — | — |
| Metric administrator, data engineer | yes | yes | yes | — | — | — |
| Business owner, release approver | yes | yes | yes | yes | yes | — |
| Domain owner, data owner | yes | — | — | — | — | yes |

Release and grant are always a person's decision. An agent's tool list does not contain those two actions; it is not that they are refused.

### 5.3 Tools for an authoring agent

The layer embeds no model. It turns learning, drafting, checking and submitting into tools, the same interface the workbench uses.

| Group | Tools |
| --- | --- |
| Learn | search released assets (through the context service); describe a source; get the contract of an object type |
| Draft | draft one object; attach evidence to a field; ask the reviewer a question |
| Check | validate; dry-run; reconcile with a baseline |
| Submit | difference and impact; propose the change |

The loop: search before drafting; one object a call, in reference order (dimension, dataset, view, business metric, technical metric); on a validation error, read it and repair, a bounded number of times; what still fails becomes a question for the reviewer.

### 5.4 Contract and validation

**Two contracts, one owner, two rules.** The kernel's contract is Cube's: what a model and a query may say is upstream's to decide, and the project decides only how far it is narrowed, by the level of the baseline. The meta-model is the project's own. It has a version, written in every candidate (5.1) and in the record of a release; within a major version it only grows, so an asset that was valid stays valid; a change that breaks comes as a new major version with a program that converts assets, and is a change with a specification of its own. Both are the project owner's to decide.

One meta-model, three artifacts derived from it: the JSON Schema given to a model and to forms; the validator; the storage formats. The validator is one implementation that runs in four places: the workbench (as WebAssembly), the command line, the agent's tools and the release plane.

| Tier | Checks | Needs |
| --- | --- | --- |
| 1 Structure | Required fields, types, controlled values and formats; an unknown field is an error; what one key requires of another in the same document | Nothing; runs in a browser |
| 2 Semantic rules | Every reference resolves to a released object; a technical metric is well formed on its view (4.2); a non-additive measure is not summed; the rules on several implementations that need no data (4.5) | The asset catalogue |
| 3 Data checks | Compiles for the target engine; dry-runs; the grain key is unique; declared cardinality holds; a technical metric reconciles with its baseline, and with the primary implementation where there is one | An engine |

A candidate passes tiers 1 and 2 before review. An object that computes passes tier 3 before release. **For a technical metric, reconciliation is a condition of release:** nothing else shows that it computes what its dictionary entry says. An error names the path, the rule and the reason: readable errors are what an agent learns from.

**Tier 3 as built**, for Presto and Druid, as `ppcube-check`:

| Check | Asks | Passes when |
| --- | --- | --- |
| Dry run | Every technical metric, by month, one row | The engine answers |
| Grain | A count of rows by the fields of a dataset's grain, where it is more than one | No row comes back |
| Join key | The same, by the key a join goes to in its target; for one to one, also by the key it comes from | No row comes back |
| Baseline | A technical metric over the period and slice of each row of its baseline that it covers | The value is within the tolerance, a fraction of the expected one |
| Primary | An alternative implementation and the primary one, month by month, over the days and values both cover | Every month agrees: within the alternative's own tolerance if it is approximate, else to nine digits |

- A check is a Cube query on the projected model, compiled by the kernel like any other. It reads through the same mandatory filters and is written by the same dialect templates; no SQL is written for a check.
- The count of rows a key check needs is added to a copy of the model, never to a released one.
- A grain is asked over the days the caller names, by the dataset's first time field, and over all rows where it has none. A join key is asked over the whole of the target: a row may join a row written at any time. The report says which days each check read; "holds in these days" is not said as "holds".
- A check that cannot be asked, for want of a connection, an engine that is not executed on, or days in common, is in the report as not run, with the reason. Nothing is passed over, and a report passes only when every check ran and passed.
- The report names the asset files it checked by one digest, so a release can tell that a report is of its assets. A failure says what was found: the key that repeats and how often, the value against the expected one, the months that differ.

## 6 Release

1. The change unit is approved. Approving content and approving release are two decisions.
2. The dependency closure is computed and released as one unit.
3. Admission checks: meaning and responsibility; implementation and security; delivery and operation.
4. Assets open to agents pass an evaluation on the locked content.
5. A snapshot is generated: the current definitions, the projected Cube model, the binding file (4.4) and a digest. It is immutable.
6. Replicas switch as a whole. Content, permissions and descriptions are never read from two snapshots in one request.
7. The released content is projected to the context service.
8. Rollback switches to the previous snapshot. A release that happened is not deleted.

To callers, each asset has one definition in effect. A snapshot number is internal.

## 7 Metric service

### 7.1 The chain

| # | Step | Does |
| --- | --- | --- |
| 1 | Entry | gRPC and client libraries, which exist for compilation; HTTP if a caller needs it, which for the product's pages is the browser gateway (7.5). Converts transport only |
| 2 | Identity and permission | Verifies the asker's credential; obtains usage permissions and row-level scope |
| 3 | Check the query | Identifiers to current definitions; an invalid query gets a structured reason |
| 4 | Plan | From the binding file, keeps the technical metrics whose coverage, dimensions and profile meet the request and the asker's permissions, and takes the first by priority; checks additivity, cardinality and time alignment; writes the Cube query on the view |
| 5 | Compile | The existing kernel: model, query and context to SQL and parameters |
| 6 | Push down | Engine adapter: binds parameters, applies session properties, quotas, cancellation |
| 7 | Result and basis | Evaluates the expression of a metric on several views; output limits; status; a number is returned only after its basis is recorded: the implementation chosen, why, and the snapshot |

Step 5 exists, with its service, and is what runs today. Steps 3 to 7 exist as libraries and a command, for a metric on one view and without a caller's identity: a query by business metric is planned, compiled, executed and answered with its basis. Step 1 exists as a gRPC service of its own (7.2), and for a browser as the gateway (7.5). Of step 2 there is a token, which admits a caller and does not identify one. There is no step that understands a phrase, and no generative model in the chain.

**Steps 3 and 4 as built**, as the library `pp-semantic-metric`. A query is written by business metric:

```json
{
  "metric": "paid_total",
  "dimensions": ["line_of_business"],
  "time": { "from": "2026-01-01", "to": "2026-03-31", "granularity": "month" },
  "filters": [{ "dimension": "payment_type", "operator": "equals", "values": ["INDEMNITY"] }],
  "needs": { "freshness": "intraday", "exactness": "exact" }
}
```

- It names a business metric and dimensions by their ids, never a view, a measure or a field. `implementation` names one technical metric and no other, to reconcile or to investigate.
- The plan is a function of the query and the binding file of a release. It reaches no engine and no store.
- An implementation answers when all of this holds: it is not deprecated; its view has a field for every dimension the query groups or filters by; the period of the query lies within the days it covers; for each dimension of its scope, an `equals` filter of the query holds the query to values it covers; and it is as exact and as fresh as the query needs.
- A query without a period is answered only by an implementation that covers all time and is not shifted or accumulated. An implementation that covers part of time would otherwise give the value of its days as the value of all time.
- Implementations are tried in the order of the binding file, larger priority first, and the first that answers is taken. The plan lists every implementation with its outcome and every reason it does not fit; this is the "why" of the execution basis.
- The plan holds the Cube query on the view of that implementation, and for each member it asks for, the dimension or the metric it is to the caller.
- Time is asked by `time`, by the time the metric is counted by. A time dimension as a grouping or in a filter is refused.
- What cannot be answered is refused with a code, the place in the query and the reasons, as a value a program reads.

Not built of these two steps: additivity and cardinality checks, a metric on several views, the asker's permissions as a condition of the choice, and filters other than `equals` and `notEquals`.

**Steps 5 to 7 as built**, for Presto and Druid, as the library `pp-semantic-compute` and the tool `ppcube-metric`:

- Everything is read from one release: its binding file and its model. A release is opened only if it is complete, and its model and binding file are the ones its record names by digest; what was changed after the release is not computed on.
- The plan is compiled by the kernel for the engine of the chosen implementation's data source and executed there by `pp-semantic-execute`. Nothing but what the kernel compiled reaches an engine.
- The rows of a plan come in one order whatever the engine: by time, then by the dimensions as asked.
- The answer names its columns by what the caller asked for, a dimension or the business metric, never by a member. A time is written `2026-01-01T00:00:00`, the start of its span, and the metric is a number, on every engine.
- The basis comes with every answer: the release with its digests; the business metric and its version; the implementation with what it computes and in what it differs from the primary one; every implementation with why it was or was not taken; the query as asked, the Cube query and the time zone; and the statement by the kernel's fingerprint and the digest of its SQL.
- A failure says which step failed. An engine's failure is its kind, without the engine's text.

Not built of these steps: an execution record that is kept, with a number to ask the basis by; the time the data is of; the asker's identity, row-level scope and quotas; output limits and masking; cancellation by the caller; and Doris.

### 7.2 Services

All read-only, by stable identifier. The input is an identifier or a structured query, never natural language or a keyword. A query names a business metric and may state what it needs of an implementation (how fresh, whether exact); it names a technical metric only to reconcile or to investigate.

| Service | Returns |
| --- | --- |
| Read definition | The current definition and contract of an asset |
| Compute | Result, status and execution number for a structured query |
| Check | Whether a query can be computed, and why not, without executing |
| Available dimensions | The dimensions a query can use, along implementation, dataset and dimension references |
| Dimension values | Candidate values with their business validity and their presence in the data |
| Compare implementations | The profiles and effective definitions of the technical metrics of one business metric, side by side |
| Execution basis | The definition, implementation, snapshot and data time behind an execution number |

Two paths share assets, permissions and records: standard metric analysis by business metric, and table analysis within the query limits of a released dataset. A table-analysis result is marked as such and never passes for a standard metric.

**As built**, the metric service is a process of its own, `ppcube-metric-service` (`pp-semantic-service`), beside the compile service and not inside it:

| Call | Is the service of the table | Returns |
| --- | --- | --- |
| `Compute` | Compute | Rows by dimension and business metric with the basis; or a refusal; or which step failed |
| `Check` | Check | The plan: the implementation, every implementation considered, the Cube query; or a refusal. Reaches no engine |
| `ListMetrics`, `GetMetric` | Read definition, Compare implementations | The business metrics of a release; one metric with its implementations side by side: profile, coverage, dimensions, what each computes and in what it differs from the primary |

- The compile service goes on compiling and holds no credential of an engine. The metric service embeds the kernel as a library, reads releases from the repository and holds the connections. A fault or a leak in it does not reach the compile service.
- Every request names the business line and the version. Nothing yet says which version is in effect; a release is opened when first asked for, held to its record, and kept, since it never changes.
- A refusal (the query cannot be answered; correct it) and a failure (the query is fine; a step failed) are different results, and neither is a transport error. A transport error is for the caller's token, a request without a release, and a service that is computing as much as it may.
- No more queries are computed at once than the host allows. One more is turned away at once and does not wait in a queue with an engine behind it.
- Beyond this host the listener needs TLS and a token, as the compile service does. The token says a caller may ask; it does not say who asks, so there is no row-level scope yet.
- The service adds no rule about metrics: what it returns is the library's answer, refusal or failure, as messages.

Not built: available dimensions and dimension values; the execution basis by a number, which needs executions to be kept; the caller's identity and what follows from it; which version is in effect; a Python client (a Java client exists, in `clients/java`); and Doris. The service counts its calls by how they ended and is deployed from a manifest of its own (8.3).

### 7.3 Permissions

Who a person is comes from an identity provider outside the layer. What they may see is granted inside it, by business metric and by a scope of dimension values ([Product design](product.md), chapter 10), and enforced at every step. Grants are designed and not built.

| Step | Enforcement |
| --- | --- |
| Projection | Assets are projected with their visibility; filtering on search is the context service's |
| Plan | Only authorized technical metrics and datasets are candidates; a dimension a technical metric does not support is refused here, since a view cannot refuse it |
| Compile | Row-level scope is a top-level security filter; an `or` in the query cannot widen it |
| Execute | Mandatory filters of a dataset cannot be bypassed |
| Output | Masking, minimum aggregation, export limits |
| Cache | Bound to definition, data batch and the full permission scope; never shared across scopes |

Explicit denial wins, layers intersect, and what cannot be decided is refused. Permission to manage a definition is not permission to see data.

### 7.4 The assets of a release, as a read service

The catalog of the product's first step needs what a release holds, offered to a caller in another process: every object of the release, the model generated from it, and what refers to what. That is a read-only service, `CatalogueService` (gRPC, package `ppcube.catalogue.v1`), designed on 2026-12-08 and built on 2026-12-09. It adds no rule about assets: what it returns is what the release recorded and what the catalogue derives from it.

**What it reads.** Everything comes from one release, named by business line and version as in 7.2, and from nowhere else:

- the definitions, from `releases/<version>/assets/<kind>/<id>.yaml`, each held to the digest its record states;
- the binding file, held to its digest;
- the generated model, from `models/<version>/…`, complete by its manifest and held to the model's digest, as a snapshot is (7.1);
- the report of the data checks, when the record names one, held to its digest.

A release that is not there, not complete or not what its record names is a failure of the release, as in 7.2. The catalogue is rebuilt from the released texts by the function the release used, so a release whose assets do not load, or whose catalogue has findings of the second tier, is such a failure too. The model is read from the release and not projected again: a release stays a function of files. A release is opened when first asked for and kept, as a snapshot is.

**Calls.**

| Call | Returns |
| --- | --- |
| `ListReleases` | The versions of a business line whose record and model manifest are there, each with the model's digest, the number of assets of each kind, and how the data checks ended, if a report was kept |
| `ListObjects` | Every asset of a release, or of one kind, by kind in the order of the chain and then by id, each with its version, name, owner and what it generates: a cube, a Cube view, a measure on a view, or nothing |
| `GetObject` | One asset: the file as released and the same document as JSON; what the catalogue derives for its kind; and the entries of the release's check report that are about it |
| `GetGeneratedModel` | The cubes and views of the release's model and the binding file, as the files the release wrote: all of them as a list, or one by name with its text |
| `GetLineage` | The references of the release's semantic model as a graph of assets and tables; for a named asset, what it refers to, what refers to it, and what it rests on and what rests on it through any number of steps |

A refusal and a failure are results, as in 7.2: an object or a file the release does not have is a refusal, a release that cannot be opened is a failure of the release, and a request without a release is an invalid argument. The listener is protected as the metric service's is, and a line of log holds no definition. Identifiers, kinds and outcomes are typed fields; documents and what is derived from them are JSON strings, as in the metric service. All five calls are built. **As built**, what the catalogue derives is built from the typed assets and returned as JSON, as are the documents; a field with an `expr` reads the columns the expression names as `{CUBE}.<column>`, and nothing is parsed as SQL. The records of a line are read on each call, so a release made a moment ago is listed at once, and a version whose model manifest is missing is not listed. The lineage of a release is computed when it is first asked for and kept with it.

What the catalogue derives for a kind:

| Kind | Derives |
| --- | --- |
| Dimension | Nothing beyond its document: the values, the attributes and the parent are as declared |
| Dataset | For each field, the dimension it stands for and the column it reads: the column of its name, or the columns its `expr` names as `{CUBE}.column`; for each measure, the field it aggregates |
| Analysis view | The members it offers, each with the path, the dataset it comes from and the dimension a field stands for; and the dimensions of the release that no field of the view stands for |
| Business metric | Its implementations in the order they are tried, with profile, coverage, dimensions, what each computes and in what it differs from the primary: the binding file's own content, which is what `GetMetric` returns |
| Technical metric | The effective definition as text; in what it differs from the primary implementation; the measure it generates on its view |
| Baseline | The technical metrics reconciled with it |

**Lineage** is read from the semantic model and not from the generated one: only there are the business metric, the dimension and the baseline. The nodes are the six kinds of asset and the tables the datasets read; a table is named by its data source and its table. These are the references, and every name in them is one the second tier has resolved:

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

**What it does not do.** It reaches no engine: no data, no structure of a table, no profile of a column. It reads no draft, no change unit and no index database, and it writes nothing. It does not know who asks: the token admits a caller, as in 7.2, and nothing is filtered by caller. It takes no phrase and does not search. It does not say which version is in effect, and it does not keep the versions of an object across releases or the change units that touched it. Beyond what rests on an object, it does not compute the product's impact list: the groups granted a metric and the checks that would have to run again are not in a release.

**Where it runs.** The logic is a library of its own, `pp-semantic-catalogue`, and the gRPC layer is thin over it. The service runs as a process of its own, `ppcube-catalogue-service`, from the same image as the other two services and with a token of its own: it needs no engine and holds no credential of one, a caller may be given the right to read definitions without the right to ask metrics, and reading definitions does not wait behind computing. As built, a release is opened once and kept up to a bound, a replica counts its calls by how they ended, and `deploy/catalogue-service.yaml` runs three replicas of it (8.3). Since the logic is a library, it could be hosted in `ppcube-metric-service` later without touching it.

**The catalogue service as built**: `ppcube-catalogue-service` is a third deployment of the same image, started with another command and with a secret of its own (`deploy/catalogue-service.yaml`). Its replicas read the repository read-only and are given nothing else: no connection to an engine and no write. A release is opened when it is first asked for and kept, as a snapshot is; a probe and a scraper ask a metrics endpoint that says how calls ended and nothing of any call. The compile service and the metric service are not changed by it.

**The gateway as built**: `ppcube-gateway` is a fourth deployment of the same image, with another command and a secret of its own (`deploy/gateway.yaml`). It is the only process a browser talks to. It holds the read tokens of the metric service and the catalogue service and the secret of its OpenID Connect client; it is given no engine, no repository and no write. Its replicas share nothing: the session is a cookie each of them can read, so a replica can be replaced without signing anyone out. The two services are not changed by it.

### 7.5 The browser gateway and the session

The product's pages run in a browser, and a browser cannot be given the shared token of a gRPC service. The gateway is the one process a browser talks to: it signs a person in, keeps the session, and calls the metric service (7.2) and the catalogue service (7.4) for that person. It is designed and built on 2026-12-09, as `pp-semantic-gateway`. It adds no rule about metrics or assets: what it returns is the two services' answer, refusal or failure, in JSON.

**Where it runs.** A fourth process, `ppcube-gateway`, from the same image as the other three, with a deployment and a secret of its own. It fronts the metric service and the catalogue service, and not the compile service, which no page of the product uses. It embeds neither, holds no credential of an engine and reads no repository. Neither service is changed by it.

**Signing in.** A person signs in through the organisation's identity provider, by OpenID Connect ([Product design](product.md), 10.1). The browser goes to `/auth/login`; the gateway starts an authorization code flow with PKCE, with a `state` and a `nonce`, and the provider sends the person back to `/auth/callback`; the gateway exchanges the code at the provider, verifies the ID token and reads from it the person's subject and display name. The deployer supplies the issuer, the client id, the client secret and the redirect URI. The product holds no secret of a person: the provider's tokens stay in the gateway and never reach the browser.

**The session** is one cookie: `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`, under the `__Host-` prefix. It holds the person's subject, display name, the issuer, and the times it was issued and ends; it is encrypted and authenticated with a key the gateway reads at start, so the browser can neither read nor forge it. Nothing is kept on the server: three replicas need no shared store, and a replica that is replaced loses nothing. A session lasts eight hours and is not renewed in silence: when it ends the person signs in again, and signing out clears it. What it does not give: a person removed at the provider keeps the session until it ends, and a stolen cookie is good until it ends. To end every session at once the gateway is restarted with a new key. The session holds no list of groups, which the first build has no use for; how groups reach the product is decided with roles and grants.

**What a request does.**

1. The browser sends the request with the cookie. Without a valid session the gateway answers `401`, and the front end starts the sign-in.
2. A request that is not a `GET` carries the header `X-Ppcube-Request: 1`; the gateway refuses one without it. A page of another origin cannot set a custom header without a preflight, and the gateway sends no CORS header, so no other origin reads or writes through a person's session.
3. The gateway turns the path into one call on one service and sends it over TLS with that service's read token, which it holds as a file of its own.
4. The answer becomes a JSON body. A refusal or a failure becomes a JSON body and a status of its own. Every answer carries `Cache-Control: no-store`.

**The API.** One path for each call of the two services:

| Method and path | Call |
| --- | --- |
| `GET /api/v1/session` | who is signed in |
| `GET /api/v1/lines/{line}/releases` | `ListReleases` |
| `GET /api/v1/lines/{line}/releases/{version}/objects?kind=` | `ListObjects` |
| `GET /api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}` | `GetObject` |
| `GET /api/v1/lines/{line}/releases/{version}/model?name=` | `GetGeneratedModel` |
| `GET /api/v1/lines/{line}/releases/{version}/lineage?kind=&id=` | `GetLineage` |
| `GET /api/v1/lines/{line}/releases/{version}/metrics` | `ListMetrics` |
| `GET /api/v1/lines/{line}/releases/{version}/metrics/{id}` | `GetMetric` |
| `POST /api/v1/lines/{line}/releases/{version}/query/check` | `Check` |
| `POST /api/v1/lines/{line}/releases/{version}/query/compute` | `Compute` |

and, for the session itself, `GET /auth/login`, `GET /auth/callback` and `POST /auth/logout`.

- A path segment is a plain name; one that is not is `400` before anything is called. `kind` is one of `dimension`, `dataset`, `view`, `business-metric`, `technical-metric`, `baseline`.
- The body of `Check` and `Compute` is the metric query of 7.1 as JSON. The gateway does not read it: it passes it on as it came, and the service validates it.
- Identifiers, kinds and outcomes keep the names the services give them. A document, or what is derived from one, which a service carries as a JSON string is a JSON value here; the gateway parses it and does not interpret it.
- How a result reads:

| Result | Status | Body |
| --- | --- | --- |
| An answer | `200` | The answer |
| A refusal: an object or file the release does not have, a query that cannot be answered | `422` | `{"refusal": …}` |
| A failure: the release, the connection, the compilation, the execution or the answer | `502` | `{"failure": …}` |
| An invalid request | `400` | `{"error": …}` |
| No session | `401` | |
| A service that does not answer in time | `504` | `{"error": …}` |
| A service that cannot be reached | `503` | `{"error": …}` |

- The gateway waits longer for `Compute` than the metric service waits for an engine: 90 seconds against 60. If the browser goes away first, the gateway drops the call; the metric service does not yet stop a computation for that (7.2).

**The pages.** The gateway serves the built front end from a directory of the image, at the same origin as the API (`--web-root`), and answers a path that is neither `/api` nor a file with `index.html`. One origin, so the cookie needs no cross-origin allowance. Until there is a front end the image is built without one, and a gateway without `--web-root` serves the API alone, as the shipped manifest does.

**Protection, log, metrics.** Beyond this host the listener needs TLS, as the services do. One line of log for a request holds the method, the route without its values, the status, how long it took and the person's subject. It holds no query, no value, no definition, no name and no mail address. The metrics are `ppcube_gateway_requests_total{route,outcome}`, `ppcube_gateway_sessions_started_total` and `ppcube_gateway_build_info{version}`; no person is a label or a value. They are on a port of their own, without a token, as the services' are.

**What the deployer supplies.** The image, by digest; a secret `pp-cube-engine-gateway` with `tls.crt`, `tls.key`, `session.key`, `oidc.client_secret`, `metric.token` and `catalogue.token`; the issuer, the client id and the redirect URI; the addresses of the two services and the certificate authority that signed their certificates.

**What it does not do.** It does not know who may see what: in the first build every person who is signed in reaches everything the two read tokens reach, and roles, grants and row-level scope come with the second step of the product. It does not say which version is in effect: the front end shows the newest version of a line and says so, until a version in effect exists (decision 15). It sends no caller to the services: who asks is known to the gateway alone, and how the services learn it is decided with identity in requests (decision 33). It takes no phrase, calls no generative model, limits no person by rate, and keeps no token of a person beyond the sign-in.

## 8 Technical structure

### 8.1 Components

One Rust workspace. Existing crates are kept as they are; new crates depend on each other through contract types only, and on the kernel in one direction: `pp-semantic-model` on `pp-cube-model` for the filter operators, `pp-semantic-projection` on both. No crate of the kernel and not the service depends on a semantic crate. The crates named are real; a component without a crate name is not built, and its name is a proposal.

| Plane | Components | State |
| --- | --- | --- |
| Entry | Service API (authoring, release, serving); authoring tools over MCP; client libraries; in-browser validation | The compile service `pp-cube-service` (gRPC: compile, validate a model, metadata, model versions), the catalogue service `ppcube-catalogue-service` (gRPC: the assets of a release) the browser gateway `ppcube-gateway` (sign-in, the session, both services as JSON) and the Java and Python clients exist; the rest is new |
| Authoring | Meta-model and schema generation; three-tier validator; change units, difference, impact; metadata and profile reading | The meta-model, its JSON Schema and tiers 1 and 2 exist as `pp-semantic-model`, and tier 3 as `pp-semantic-check` on Presto and Druid; the rest is new |
| Release | Admission and evaluation; snapshot; projection to the Cube model and to the context service | Projection to the Cube model and the binding file exist as `pp-semantic-projection`; a release from asset files to a model version the compile service offers exists as `pp-semantic-release`, without admission, approval or switching (8.2); the rest is new |
| Serving | Query check and planning; permission enforcement; engine adapters; execution basis | New. The example's back ends and the integration kit show the chain end to end by hand: compile, execute, row-level filters. Executing one compiled statement on Presto or Druid exists as a library, `pp-semantic-execute`; reading the assets of a release, with what is derived from them, exists as a library, `pp-semantic-catalogue` |
| Compile kernel | `pp-cube-compile`, `pp-cube-adapter`, `pp-cube-dialect`, `pp-cube-model`; hosted by `pp-cube-service` | Exists |
| Verification | Conformance cases (`pp-cube-conformance`), engine tiers, comparison with Cube Core, integration kit | Exists; the cases include a projected model |

### 8.2 Storage

| Store | Holds | Authority |
| --- | --- | --- |
| Asset repository (object storage) | Asset files and release snapshots (definitions, Cube model, binding file), immutable by version | **Authoritative** |
| Index database | Indexes, drafts, change units with their comments, approval and release records, other information about assets. A change unit can be exported and imported as asset files; who approved is also written into the record of a release, in the repository | Derived or working state |
| Execution records (append-only) | The basis of every execution | Authoritative for what was executed |

As built, a business line holds three things side by side in the repository:

```text
<business line>/assets/<kind>/<id>.yaml            what people and agents write
<business line>/releases/<version>/release.json    what was released: each asset by version and digest, the model's digest
                                  /bindings.json   the binding file (4.4)
                                  /checks.json     the report of the data checks (5.4), if one was given
                                  /assets/…        the definitions, as they were at the release
<business line>/models/<version>/cubes/<cube>.yml  the projected Cube model,
                                /views/<view>.yml  which the compile service reads
                                /manifest.json     written last: the version is complete
```

**Shared between business lines** (decided, not built). Dimensions and business metrics are a layer reused across lines, and a release takes the assets of one line. So there is a shared space, a business line of its own in the repository that holds only dimensions and business metrics and is released by itself, with its own owners approving. A business line refers to what is shared by id, and its release pins one version of the shared space and writes it into its record, so a release stays a function of files. Datasets, analysis views, technical metrics and baselines are never shared: they are about one line's data. When the shared space has a new version, the lines that use what changed are told that a review is due; none follows by itself.

The model store was built to read `models` and to leave what lies beside it alone; a version directory there admits only the Cube model's files. So the definitions and the binding file of a snapshot are recorded beside `models`, under `releases`, and the model directory stays what it was.

A release is a function of the asset files and, if one is given, of the report of their data checks: the same files give the same release, byte for byte. A version is written once and never replaced. What was released is recorded first, the model after it and the model's manifest last, so a release that is interrupted is not offered by the compile service. `ppcube-release check` validates and projects without writing; `ppcube-release release` writes.

A release takes the report of the data checks as a file (`--checks`). It reaches no engine itself, so it can be made where no engine is. The report names the asset files it checked by one digest; a report of other files is refused, since what a release keeps has to be of what it releases. The report is kept as it was given, and the record says how many checks passed, failed and did not run, or that there was no report. With `--require-checks` there is a release only with a report in which every check ran and passed. That is a switch for now: until approval exists, whoever releases decides whether to set it, and the record says whether it was set. It is a control of the procedure and not a defence: whoever can write the assets can write a report.

What a release is not yet: there is no change unit, no approval and no admission check in front of it, so the asset files in the repository are what is released; it writes to a directory tree, such as a mounted share, and not yet to a bucket by the S3 protocol, which the compile service already reads; and replicas pick a new version up by following the store, with no switching as a whole and no rollback beyond naming an earlier version.

### 8.3 Deployment

| | Control plane | Data plane |
| --- | --- | --- |
| Holds | Authoring and release | Metric service replicas |
| Nature | Low frequency, strongly consistent, stateful | High frequency, read-only, stateless |
| Credentials | A dedicated read-only account for dry runs; never the asker's credential | The asker's credential, per request |
| Between them | The snapshot, and nothing else | |

A failure of authoring or release does not affect queries on what is already released.

**The control plane as designed**: one service, the authoring service, a process of its own beside the three there are. It holds the index database and the right to write to the repository, and it calls the libraries that exist: validation, projection, release and the data checks. Release is one of its actions, and only a release approver may call it. The compile service, the metric service and the catalogue service read the repository and are not changed by it; when it is down, what is released is still served. It is not built.

**The data plane as built**: the metric service is deployed as replicas of its own, beside the compile service's, from the same image started with another command (`deploy/metric-service.yaml`). The two are separate deployments with separate secrets, and only the metric service is given a connection to an engine. Its replicas are stateless and read the repository read-only; a probe and a scraper ask a metrics endpoint that says how calls ended and nothing of any call. The account it asks engines with is one read-only account of the service, from its connection file: there is no asker's credential yet, which is the difference between this and the row above.

## 9 What exists, and the order of work

| Phase | Content | Done when |
| --- | --- | --- |
| P0, exists | Compile kernel for the B0 and B1 baselines on three engines; model store on a directory or an S3-protocol bucket; three-replica deployment; release with a signed image; Java and Python clients with a runnable example; an integration test kit | — |
| P1 Contract and authoring by people | Meta-model and JSON Schema; three-tier validator, also as WebAssembly; asset repository, index database and change units; projection to the Cube model and the binding file, with golden and executed cases for the table in 4.3; the effective definition; command line and a minimal workbench | A person can define the five kinds of asset in the project and pass validation |
| P2 Release and metric service | Admission, snapshots, switching and rollback; query check, implementation choice and available dimensions; permission enforcement and engine execution; execution basis; projection to the context service; service interfaces | Define, release and compute close within the project |
| P3 Authoring with agents | Authoring tools and context reading; the draft-and-repair loop with evidence; automated reconciliation and data checks; release evaluations; measures such as acceptance rate | A change unit submitted by an agent can be reviewed as it is |
| P4 Governance and optimization | Periodic review and impact analysis; pre-computation and acceleration; controlled capabilities opened one by one; executed-SQL performance against Cube Core; capacity and load | Improvement from operating data |
| P5 Existing data | A synchronizing converter from existing model definitions into assets of this layer | Existing definitions arrive as change units and pass the same validation |

**P5 is last on purpose.** The layer is developed as a new system: its contract, validation and services are designed for what they should be, not for what existing data happens to look like. Existing definitions are converted at the end by a program that keeps them in step, and what it produces goes through the same change units and the same validation as anything else. Nothing in P1 to P4 depends on it.

No schedule is given. Each phase is delivered as several changes, each one independently usable capability. Of P1, four pieces exist. A release, in `crates/pp-semantic-release`: the asset files of a business line, checked and projected, written as a model version the compile service loads, with its definitions and binding file (8.2). Projection to the Cube model and the binding file, in `crates/pp-semantic-projection`, for a technical metric on one view; a projected model is executed on the three engines by the execution cases. And two in `crates/pp-semantic-model`: the meta-model, with the check of one document (tier 1) and the JSON Schema; and the catalogue, with the check of assets taken together (tier 2). The catalogue computes the effective definition of a technical metric and holds the rules of 4.5 on several implementations, but for reconciliation, which needs an engine. Towards tier 3 and the metric service, one piece exists: `pp-semantic-execute` runs one compiled statement on Presto or Druid with a read-only account's connection and returns its rows; Doris is not executed on yet, and nothing uses the library yet. A baseline is an asset file and is checked in tiers 1 and 2; reconciling with it is. The data checks of tier 3 exist as `pp-semantic-check` for Presto and Druid: dry runs, unique grains, join keys, baselines and the primary implementation (5.4). A release keeps their report and, when it is told to, requires that every check ran and passed (8.2). Of P2, the first piece exists: `pp-semantic-metric` checks a query by business metric against the binding file of a release, chooses the implementation that answers and writes the Cube query (7.1). The second: `pp-semantic-compute` computes such a query on a release, on Presto or Druid, and answers with the basis. The third: `pp-semantic-service` offers it over gRPC, as a process beside the compile service (7.2); no record of an execution is kept. A Java client speaks to it (`MetricClient`, beside the client of the compile service); a Python one does not yet. The fourth: `pp-semantic-catalogue` opens a release, holds it to its record and derives its objects, the files of the generated model and lineage; `pp-semantic-catalogue-service` offers that over gRPC as a third process, which reaches no engine (7.4). The fifth: `pp-semantic-gateway` is the process a browser talks to; it signs a person in at an OpenID Connect provider, keeps the session as an encrypted cookie and offers the two services as JSON, as a fourth process that is given no engine and no repository (7.5).

## 10 Decisions

Decided by the owner on 2026-12-01:

| # | Decision |
| --- | --- |
| 1 | Model management, permission enforcement, execution and the execution basis belong to this project |
| 2 | Business metrics and dimensions are a new layer above the kernel, reused globally; the kernel's Cube contract is not extended |
| 3 | An object-storage repository is the authority for assets; a database is the index and holds other information about assets |
| 4 | Apache Spark is not in scope for now; the engines are Presto, Apache Doris and Apache Druid |
| 5 | The unified context service for agents belongs to the context service; this layer projects into it one way and serves by identifier |
| 6 | All writes go through one authoring interface; the authoring agent is one caller of it, not its only user |
| 7 | The layer is built as a new system; conversion of existing data is a synchronizing program developed last |
| 8 | A technical metric is defined on analysis views, by the measures and dimensions a view offers; the analysis view is a fifth kind of asset |
| 9 | Replaced by 10 on 2026-12-02. It put the formula in the business metric, over named terms |

Decided by the owner on 2026-12-02:

| # | Decision |
| --- | --- |
| 10 | A business metric is a dictionary entry: a definition, and a formula in words. A technical metric holds the expression, the filters and the shifts in time, on the measures of a view. The two are decoupled and tied by `implements`. A classification of business metrics into atomic, derived and composite was considered and rejected as too heavy for business owners |
| 11 | The implementations of one business metric are told apart by a declared profile and a computed effective definition; reconciliation is a condition of release |
| 12 | The vocabulary of a technical metric follows dbt's metric specification where it fits, without a promise of compatibility; a filter is the kernel's structured filter, not SQL |

Decided by the owner on 2026-12-05 and 2026-12-06:

| # | Decision |
| --- | --- |
| 13 | After the data checks, the compute loop comes first: the plan of a query by business metric, its computation, the metric service, a client. Authoring for people who are not engineers comes after |
| 14 | The metric service is a process of its own that embeds the kernel as a library. The compile service stays as it is: it compiles and holds no credential of an engine |
| 15 | A request to the metric service names the business line and the version. A pointer to the version in effect, switching and rollback are a later change |
| 16 | Execution on Doris waits. Doris 2.1.8 answers a prepare with a packet two bytes short of MySQL's protocol, which the maintained clients in Rust do not read, and it has no prepared statements in SQL |
| 17 | Replaces part of 1.2 as first written. A person is authenticated outside the layer; what a person may do is decided inside it: roles, the metrics a person may ask and their row-level scope are granted in the product, by domain owners, with a record. The product is designed in [Product design](product.md) |

Decided by the owner on 2026-12-07:

| # | Decision |
| --- | --- |
| 18 | Drafts and change units are working state, kept in the index database, as 8.2 assumed. The asset repository is the authority for what is released; a change unit can be exported and imported as asset files, and the record of a release says who approved each change unit |
| 19 | The upstream pin moves when a fix or a capability of upstream is needed, not on a calendar. The cost of moving it stays unmeasured until then (kernel design, 6.9) |
| 20 | Both contracts are the project owner's. Of the kernel's Cube contract the content is upstream's and the project decides only how far it is narrowed. The semantic meta-model is the project's own: it carries a version, grows without breaking within a major version, and a breaking change comes with a conversion (5.4) |
| 21 | Authoring and release are offered by a third service, the authoring service, on the control plane. Release is an action of it that only a release approver may call. The compile service and the metric service stay read-only (8.1, 8.3) |
| 22 | The inputs of a technical metric on several views are obtained by one query on the cubes behind the views, which the kernel merges by fact. At first all inputs are in one data source; inputs in different data sources are refused (4.3) |
| 23 | A `one_to_many` join, from a dimension's dataset to a fact, is to be admitted, in stages, as the next level of the baseline: upstream's planner supports it and removes the repetition it causes. The kernel first, on Presto and Doris, and on Druid once it has executed at size; then the semantic layer. It is scheduled after the first step of the product. All three stages are built (4.3) |
| 24 | A filter on a calculated input is pushed down into every aggregate the calculation uses, in every case, shifted and accumulated inputs included (4.3) |
| 25 | Dimensions and business metrics are shared between business lines through a shared space that is released by itself; the release of a business line pins a version of it (8.2) |
| 26 | An input may say that it counts as zero where it has no value: `fill_nulls_with: 0`, on the input, zero only, never on a denominator (4.2) |

Decided by the owner on 2026-12-08:

| # | Decision |
| --- | --- |
| 27 | The next piece of work is a read-only service for the assets of a release: the interface is designed first (7.4), then one change builds it. The service carries no identity and no permission |

Decided by the owner on 2026-12-09:

| # | Decision |
| --- | --- |
| 28 | The service for the assets of a release runs as a process of its own, `ppcube-catalogue-service`, with a token of its own; its logic is a library of its own, `pp-semantic-catalogue` (7.4) |
| 29 | Its answers hold identifiers, kinds and outcomes as typed fields and documents as JSON strings, as the metric service does (7.4) |
| 30 | The first build carries all five calls, the list of releases and the checks a release kept included (7.4) |
| 31 | The browser gateway is a fourth process, `ppcube-gateway`, from the same image, with a deployment and a secret of its own. It fronts the metric service and the catalogue service, not the compile service, and changes none of them (7.5) |
| 32 | The session is a cookie encrypted with the gateway's key, short-lived, and nothing is kept on the server: three replicas need no shared store. Ending every session at once means restarting the gateway with a new key (7.5) |
| 33 | In the first build the gateway holds the read tokens of the two services and sends no caller with a request: who asks is known to the gateway alone. How the services learn who asks is decided with identity in requests, roles and grants (7.5) |
| 34 | The gateway serves the built front end from the same origin as the API, so the session cookie needs no cross-origin allowance (7.5) |

## 11 Open

One point is open: how the services learn who asks, which 7.5 leaves to the design of identity in requests (decision 33). The nine questions that stood here were decided as decisions 18 to 26, and the three points of 7.4 as decisions 28 to 30. Decision 26 is built for a metric on one view; decisions 21 to 25 are designed and not built; what building them raises is added here.
