# Semantic layer design

| Item | Value |
| --- | --- |
| Version | 0.2, public edition |
| Date | 2026-12-01 |
| Status | Scope decided by the owner on 2026-12-01; nothing in this document is implemented unless chapter 9 says so |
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
| Authenticating a person and deciding what they may do | An identity and permission service; this layer enforces its conclusions |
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

- **Projection is one way and can be rebuilt.** After a release succeeds, the layer pushes names, definition summaries, references, available dimensions and the snapshot digest. The context service switches its own generation only after it has checked what it received. The authoritative definitions stay here.
- **A rule is implemented once.** Whatever depends on join cardinality, coverage or additivity (choosing an implementation, resolving the dimensions available to a query) is decided in this layer. The context service shows the projected result and does not compute it again.
- **One way to write, more than one author.** Every write is a change unit submitted through the authoring interface. People and the authoring agent are both callers. Drafting with a model, wherever it is offered in a user interface, calls the authoring agent; the layer does not embed a second drafting service.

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

## 3 Product structure

Three planes, five kinds of asset.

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
| 2 Dimension | Entity or categorical; attributes, hierarchy, references between dimensions | Complete value list; hierarchy cardinality holds | Business owner approves | Propose candidates with sources |
| 3 Logical dataset | Grain and unique key; measures with aggregation and additivity; mapping of fields to dimensions; joins with cardinality; mandatory filters | Key unique in the data; cardinality holds; compiles and dry-runs | Data engineer | Draft from structure and profile; repair from errors |
| 4 Analysis view | A root dataset; the join paths taken from it; the measures and fields taken along each path; the dimension each field stands for | Every path exists; a dimension is reached by one path only | Data engineer | Draft from the datasets and their joins |
| 5 Business metric | Subject, named terms, formula over the terms, qualifiers, time basis, applicable dimensions, unit and precision; no physical source | References released; not a duplicate | Business owner approves | Draft from documents and existing reports; never invent a dimension |
| 6 Technical metric | Each term of the formula bound to a measure of a view; coverage; supported dimensions | Adds or removes no qualifier; reconciles with a baseline | Technical owner | List the measures a term can bind to; reconcile |
| 7 Release | Admission, evaluation, snapshot of the dependency closure | Every admission check passes, or is not applicable with a reason | Release approver | Gather results; cannot approve |
| 8 Metric service | Read, compute, dimension values, execution basis | Permissions, additivity and time alignment on every request | Operations | Call it through the context service |

The order of generation is the order of reference: dimension, dataset, analysis view, business metric, technical metric. A missing dependency is reported; it is never created implicitly.

## 4 Semantic object model

Two layers. The business layer says what a thing is and how it is calculated. The data layer says where the data is and how to get it. The business layer never references a physical source.

| Asset | Layer | Content | References |
| --- | --- | --- | --- |
| Dimension | Business | Type, attributes, hierarchy, time basis | Master data or a value list |
| Business metric | Business | Named terms and a formula over them; qualifiers, time basis, applicable dimensions, unit and precision | Dimensions, other business metrics |
| Logical dataset | Data | Grain, measures, field mapping, joins, mandatory filters, query limits | Dimensions |
| Analysis view | Data | A root dataset, join paths, the measures and fields taken along each, the dimension each field stands for | Datasets, dimensions |
| Technical metric | Data | Binding of each term to a measure of a view; coverage; supported dimensions; no formula, no join path, no SQL | One business metric, one or more views |

Business metrics and dimensions are a layer above the kernel, reused across datasets and engines. They are not added to the kernel's contract.

The layers reference downwards only: a technical metric names members of a view, a view names members of datasets, and only a dataset names a table or writes SQL. One file an asset, in the asset repository: `dimensions/`, `datasets/`, `views/`, `metrics/`, `technical-metrics/`.

### 4.1 The formula of a business metric

A business metric declares **terms** and a **formula** over them. It names no table, field, view or measure.

```yaml
id: indemnity_severity
version: 2
terms:
  indemnity_paid:
    meaning: Indemnity paid
    kind: amount                 # a closed set: amount, count, distinct_count, …
    unit: currency
    qualifiers:                  # structured; they reference dimensions only
      - { dimension: payment_type, in: [INDEMNITY] }
  reported_claims:
    meaning: Claims reported
    kind: count
formula: indemnity_paid / reported_claims
on_zero: "null"
time_basis: accounting_date
applicable_dimensions: [line_of_business, region, loss_cause]
unit: currency
precision: 2
```

- **A term is one aggregated quantity.** What kind of aggregate it is, its unit and its qualifiers are stated on the term. A window or a shift in time (`window: year_to_date`, `shift: -1 year`, from a closed set) is a property of a term as well.
- **The formula is arithmetic on aggregated terms.** Its grammar is closed: term names, `+ - * /`, parentheses, numbers. No function, no SQL. `indemnity_paid / reported_claims` is therefore always a ratio of two sums and cannot be implemented as a sum of ratios. A metric of one term has that term's name as its formula.
- **An identifier in the formula is a term of this metric or the identifier of another released business metric.** Nothing else resolves.
- The formula is stored as text and parsed to a normalized expression tree; two metrics with the same tree over equal terms are duplicates.

### 4.2 The technical metric

A technical metric says where the terms of one business metric are found. **The correspondence is by name and written out:** the keys of `bindings` are the term names of the business metric.

```yaml
id: tm_indemnity_severity
implements: { metric: indemnity_severity, version: 2 }
bindings:
  indemnity_paid:  claims_overview.indemnity_paid
  reported_claims: claims_overview.claim_count
time: { claims_overview: paid_at }
dimensions: { exclude: [loss_cause] }      # default: every dimension of the view
coverage: { from: 2024-01-01, scope: { line_of_business: [PROPERTY, MOTOR] } }
priority: 10
baseline: { source: finance-monthly-report, tolerance: 0.005 }
```

It holds no formula, no join path and no SQL. The formula is the business metric's, so a second technical metric of the same business metric, on another view or another engine, computes the same expression with other bindings.

Tier 2 of validation (5.4) checks a binding before review:

| Check | Rule |
| --- | --- |
| Complete | The keys of `bindings` are exactly the terms of the business metric |
| Kind | The aggregation, additivity and unit of the bound measure fit the term's `kind` and `unit` |
| Qualifiers | The qualifiers the bound measure carries are exactly the term's. A measure with fewer gets a generated measure with the missing filters (4.3); a measure with more is an error |
| Reach | The time member and every supported dimension are reachable for **every** term |
| Metric references | A business metric referenced in the formula has a released technical metric on the same views |

Qualifiers can be compared only if they are stated the same way on both sides. **A measure of a dataset therefore declares its filters as structure** (a field mapped to a dimension, and values), from which its Cube `filters` are generated. A measure whose filter is free SQL cannot be shown equal to a term: tier 2 reports it as unproven, a reviewer decides, and reconciliation in tier 3 is the safeguard.

What is automatic is the search, not the correspondence: when drafting, a tool lists the measures of a view that fit a term by kind, unit and qualifiers. The file always holds the written pair.

### 4.3 Projection to the kernel's model

At release, the data layer is projected to the Cube model the kernel compiles. The projection is deterministic and can be rebuilt.

| Semantic asset | Cube model |
| --- | --- |
| Logical dataset | A cube: `sql_table`, `data_source`, `joins`; not offered to callers of the metric service |
| Measure | `measures`: `type`, `sql`, `filters`, `rolling_window` |
| Field mapping | `dimensions`: `sql`, `type`, `granularities` |
| Mandatory filter | The cube's `sql`, or a filter the service passes as a security filter |
| Analysis view | A view: one `join_path` and its `includes` for each path |
| Qualifier of a term | A generated measure with `filters` in the dataset's cube, from the base measure and the field mapped to the dimension |
| Technical metric on one view | A generated measure of type `number` in the view's root cube, added to the view's `includes` |
| Technical metric on several views | No measure; its terms and formula go to the binding file (4.4) |
| Time basis | A time dimension |
| Row-level permission | Never in the model: the compile context's security filters |

**A technical metric is defined above the view and projected below it.** A Cube view takes members in and cannot define a measure, and a measure belongs to a cube. So the release plane resolves each bound view member to its cube member, replaces the term names in the expression tree by those references, and writes one `number` measure into the view's root cube. The example above gives, in the cube of payments:

```yaml
- name: tm_indemnity_severity
  type: number
  sql: "{indemnity_paid} / NULLIF({claims.claim_count}, 0)"
  meta: { technical_metric: tm_indemnity_severity, business_metric: indemnity_severity, version: 2 }
```

and adds `tm_indemnity_severity` to the `includes` of `claims_overview`. A metric of one term is wrapped the same way, so every technical metric has one member address.

What the kernel was asked, on the pinned planner, before this was written:

| Question | Answer |
| --- | --- |
| Does a `number` measure that wraps a measure with a rolling window compile to the same SQL as the measure itself? | Yes, apart from the column alias |
| Can a view reach two facts? | No. A view has one root, and the baseline has `many_to_one` and `one_to_one` joins only, so a view reaches one fact and what that fact points to |
| Can one measure divide measures of two facts that share only a dimension? | No. The query is refused: no join path connects the cubes |
| Can one query take a measure from each of two views and a dimension they share? | No, refused. Without a dimension it compiles |
| Can one query take a measure from each of two facts' cubes and a dimension they share? | Yes: one aggregate per fact, merged on the dimension |

This draws the line. **A technical metric whose terms sit in one view is one measure of that view**, and filtering, ordering and limiting by it happen in the engine. **A technical metric whose terms sit in different facts binds terms on several views**; the metric service obtains the terms at the requested grain and evaluates the formula on the aggregated rows, and it refuses a filter, an order or a limit by that metric that it cannot apply itself. How the terms are obtained, in one query on the cubes behind the views or in one query a view, is open (chapter 11).

Two consequences of using views as Cube means them:

- A view opens all its dimensions to all its measures. That a technical metric supports fewer dimensions than its view has is enforced by tier 2 and by the metric service, not by the kernel. A caller of the compile service that does not go through the metric service is not held to it.
- A view serves both paths of 7.2: metric analysis and table analysis read the same views.

### 4.4 The mapping between business and technical metrics

- **The authority is one field:** `implements` in the technical metric. The direction is technical to business, many to one. A business metric does not list its implementations.
- **The index database** answers the reverse question: the implementations of a business metric, their coverage and state. It can be rebuilt.
- **The snapshot** carries a binding file, `bindings.json`, generated beside the Cube model. The kernel does not read it; the metric service does. For each business metric it lists its technical metrics, and for each of them: the views; the measure member, or the terms with their members and the expression tree; the member of each dimension in each view; the time members; coverage, data source and priority. A Cube view cannot rename a member to a dimension's identifier, which is why the correspondence is written here.
- **Trace:** every generated measure carries `meta` with the technical metric, the business metric and its version, so compiled SQL leads back to a definition.
- **Versions:** a technical metric pins the version of the business metric it implements. A new version of the business metric marks its technical metrics for review; admission refuses one that implements a version not released.

**The result of projection must be a valid Cube model.** That is what keeps the comparison with Cube Core possible and an upstream upgrade judgeable; see [Engine kernel design](engine-kernel.md), 6.10. If a concept of this layer cannot be projected to a valid Cube model, the projection rule changes, not the kernel contract.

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

One meta-model, three artifacts derived from it: the JSON Schema given to a model and to forms; the validator; the storage formats. The validator is one implementation that runs in four places: the workbench (as WebAssembly), the command line, the agent's tools and the release plane.

| Tier | Checks | Needs |
| --- | --- | --- |
| 1 Structure | Required fields, types, controlled values; an unknown field is an error | Nothing; runs in a browser |
| 2 Semantic rules | Every reference resolves to a released object; the formula parses and names only terms and released metrics; bindings are complete and fit their terms (4.2); supported dimensions within applicable dimensions and reachable for every term; no qualifier added or removed; a non-additive measure is not summed; no duplicate metric | The asset catalogue |
| 3 Data checks | Compiles for the target engine; dry-runs; the grain key is unique; declared cardinality holds; reconciles with a baseline | An engine |

A candidate passes tiers 1 and 2 before review. An object that computes passes tier 3 before release. An error names the path, the rule and the reason: readable errors are what an agent learns from.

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
| 1 | Entry | gRPC, HTTP, client libraries; converts transport only |
| 2 | Identity and permission | Verifies the asker's credential; obtains usage permissions and row-level scope |
| 3 | Check the query | Identifiers to current definitions; an invalid query gets a structured reason |
| 4 | Plan | Chooses the technical metric by coverage and priority from the binding file; resolves available dimensions; checks additivity, cardinality and time alignment; writes the Cube query on the view |
| 5 | Compile | The existing kernel: model, query and context to SQL and parameters |
| 6 | Push down | Engine adapter: binds parameters, applies session properties, quotas, cancellation |
| 7 | Result and basis | Evaluates the formula of a metric bound on several views; output limits; status; a number is returned only after its basis is recorded |

Step 5 is the project as it stands today. There is no step that understands a phrase, and no generative model in the chain.

### 7.2 Services

All read-only, by stable identifier. The input is an identifier or a structured query, never natural language or a keyword.

| Service | Returns |
| --- | --- |
| Read definition | The current definition and contract of an asset |
| Compute | Result, status and execution number for a structured query |
| Check | Whether a query can be computed, and why not, without executing |
| Available dimensions | The dimensions a query can use, along implementation, dataset and dimension references |
| Dimension values | Candidate values with their business validity and their presence in the data |
| Execution basis | The definition, implementation, snapshot and data time behind an execution number |

Two paths share assets, permissions and records: standard metric analysis by business metric, and table analysis within the query limits of a released dataset. A table-analysis result is marked as such and never passes for a standard metric.

### 7.3 Permissions

The decision is external; enforcement is at every step.

| Step | Enforcement |
| --- | --- |
| Projection | Assets are projected with their visibility; filtering on search is the context service's |
| Plan | Only authorized technical metrics and datasets are candidates; a dimension a technical metric does not support is refused here, since a view cannot refuse it |
| Compile | Row-level scope is a top-level security filter; an `or` in the query cannot widen it |
| Execute | Mandatory filters of a dataset cannot be bypassed |
| Output | Masking, minimum aggregation, export limits |
| Cache | Bound to definition, data batch and the full permission scope; never shared across scopes |

Explicit denial wins, layers intersect, and what cannot be decided is refused. Permission to manage a definition is not permission to see data.

## 8 Technical structure

### 8.1 Components

One Rust workspace. Existing crates are kept as they are; new crates depend on each other through contract types only, and on the kernel in one direction. Names of new components are proposals.

| Plane | Components | State |
| --- | --- | --- |
| Entry | Service API (authoring, release, serving); authoring tools over MCP; client libraries; in-browser validation | Client libraries exist; the rest is new |
| Authoring | Meta-model and schema generation; three-tier validator; change units, difference, impact; metadata and profile reading | New |
| Release | Admission and evaluation; snapshot; projection to the Cube model and to the context service | New; the snapshot store exists as the model store |
| Serving | Query check and planning; permission enforcement; engine adapters; execution basis | New |
| Compile kernel | `pp-cube-compile`, `pp-cube-adapter`, `pp-cube-dialect`, `pp-cube-model` | Exists |
| Verification | Conformance cases, engine tiers, integration kit, the pinned upstream planner | Exists |

### 8.2 Storage

| Store | Holds | Authority |
| --- | --- | --- |
| Asset repository (object storage) | Asset files and release snapshots (definitions, Cube model, binding file), immutable by version | **Authoritative** |
| Index database | Indexes, drafts, change units, approval and release records, other information about assets | Derived or working state |
| Execution records (append-only) | The basis of every execution | Authoritative for what was executed |

### 8.3 Deployment

| | Control plane | Data plane |
| --- | --- | --- |
| Holds | Authoring and release | Metric service replicas |
| Nature | Low frequency, strongly consistent, stateful | High frequency, read-only, stateless |
| Credentials | A dedicated read-only account for dry runs; never the asker's credential | The asker's credential, per request |
| Between them | The snapshot, and nothing else | |

A failure of authoring or release does not affect queries on what is already released.

## 9 What exists, and the order of work

| Phase | Content | Done when |
| --- | --- | --- |
| P0, exists | Compile kernel for the B0 and B1 baselines on three engines; model store on a directory or an S3-protocol bucket; three-replica deployment; release with a signed image; Java and Python clients with a runnable example; an integration test kit | — |
| P1 Contract and authoring by people | Meta-model and JSON Schema; three-tier validator, also as WebAssembly; asset repository, index database and change units; projection to the Cube model and the binding file, with golden cases for each row of the table in 4.3; command line and a minimal workbench | A person can define the five kinds of asset in the project and pass validation |
| P2 Release and metric service | Admission, snapshots, switching and rollback; query check, implementation choice and available dimensions; permission enforcement and engine execution; execution basis; projection to the context service; service interfaces | Define, release and compute close within the project |
| P3 Authoring with agents | Authoring tools and context reading; the draft-and-repair loop with evidence; automated reconciliation and data checks; release evaluations; measures such as acceptance rate | A change unit submitted by an agent can be reviewed as it is |
| P4 Governance and optimization | Periodic review and impact analysis; pre-computation and acceleration; controlled capabilities opened one by one; executed-SQL performance against Cube Core; capacity and load | Improvement from operating data |
| P5 Existing data | A synchronizing converter from existing model definitions into assets of this layer | Existing definitions arrive as change units and pass the same validation |

**P5 is last on purpose.** The layer is developed as a new system: its contract, validation and services are designed for what they should be, not for what existing data happens to look like. Existing definitions are converted at the end by a program that keeps them in step, and what it produces goes through the same change units and the same validation as anything else. Nothing in P1 to P4 depends on it.

No schedule is given. Each phase is delivered as several changes, each one independently usable capability.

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
| 9 | The formula belongs to the business metric, over named terms; a technical metric binds the terms by name and holds no formula |

## 11 Open

| # | Question |
| --- | --- |
| 1 | Whether drafts and change units also live in object storage, or in the index database as this document assumes |
| 2 | The cost of moving the upstream pin, which has not moved since the kernel was built; see the kernel design, 6.9 and 6.10 |
| 3 | Who owns each of the two contracts: the kernel's Cube contract and the semantic meta-model |
| 4 | How the service interfaces of today's compile service merge with the new authoring, release and serving interfaces |
| 5 | How the terms of a technical metric on several views are obtained: one query on the cubes behind the views, which the kernel merges by fact, or one query a view, merged by the service; and which time member aligns two facts |
| 6 | Whether the baseline should admit a join from a dimension's dataset to a fact, which would let one view reach two facts and such a metric be one measure |
