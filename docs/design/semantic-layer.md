# Semantic layer design

| Item | Value |
| --- | --- |
| Version | 0.1, public edition |
| Date | 2026-12-01 |
| Status | Scope decided by the owner on 2026-12-01; nothing in this document is implemented unless chapter 9 says so |
| Scope | The whole metric semantic layer: defining logical datasets, dimensions and metrics, releasing them, and serving metrics |
| Companion documents | [Engine design](engine-design.md) and [Engine kernel design](engine-kernel.md), which describe the compile kernel this layer is built around |

This document widens the scope of the project. Until now it was a compile kernel: a Cube model, a query and a compile context in; SQL and parameters out. The owner decided that the project takes on the whole metric semantic layer, with the kernel as one step inside it. This is a design, not evidence of implemented support. Implemented behaviour is recorded in `openspec/specs/`.

## 0 Conclusions first

1. **One chain, in one project.** Logical dataset → dimension → business metric → technical metric → release → metric service.
2. **People and agents author through the same path.** One contract, one validator, one kind of change. An agent may draft and validate; a person approves and releases.
3. **Serving is deterministic.** The metric service calls no generative model. Resolution by identifier, permission enforcement, planning, compilation and execution follow program rules.
4. **The compile kernel is kept as it is.** It stays a pure function that compiles and never executes. Everything new is built above it and depends on it, never the other way.
5. **Retrieval for agents is not here.** A separate context service owns terms, analysis scenarios, search and context for question-answering agents. This layer projects its released content into it, one way, and serves by stable identifier.
6. **Built as a new system.** Existing data and existing models are not a design input. A synchronizing converter for them is the last piece of work, not the first.

## 1 Scope and boundaries

### 1.1 What the layer takes on

- The authoritative definition of four kinds of asset: dimensions, logical datasets, business metrics, technical metrics.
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

Three planes, four kinds of asset.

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
| 4 Business metric | Subject, formula, qualifiers, time basis, applicable dimensions, unit and precision; no physical source | References released; not a duplicate | Business owner approves | Draft from documents and existing reports; never invent a dimension |
| 5 Technical metric | Each formula item bound to a dataset measure; coverage; supported dimensions | Adds or removes no qualifier; reconciles with a baseline | Technical owner | Find bindable measures; reconcile |
| 6 Release | Admission, evaluation, snapshot of the dependency closure | Every admission check passes, or is not applicable with a reason | Release approver | Gather results; cannot approve |
| 7 Metric service | Read, compute, dimension values, execution basis | Permissions, additivity and time alignment on every request | Operations | Call it through the context service |

The order of generation is the order of reference: dimension, dataset, business metric, technical metric. A missing dependency is reported; it is never created implicitly.

## 4 Semantic object model

Two layers. The business layer says what a thing is and how it is calculated. The data layer says where the data is and how to get it. The business layer never references a physical source.

| Asset | Layer | Content | References |
| --- | --- | --- | --- |
| Dimension | Business | Type, attributes, hierarchy, time basis | Master data or a value list |
| Business metric | Business | Six attributes; the formula is structured items, not free text | Dimensions, other business metrics |
| Logical dataset | Data | Grain, measures, field mapping, joins, mandatory filters, query limits | Dimensions |
| Technical metric | Data | Binding of formula items to measures; coverage; supported dimensions; a composition of measures, never free SQL | One business metric, one or more datasets |

Business metrics and dimensions are a layer above the kernel, reused across datasets and engines. They are not added to the kernel's contract.

### 4.1 Projection to the kernel's model

At release, the data layer is projected to the Cube model the kernel compiles. The projection is deterministic and can be rebuilt.

| Semantic asset | Cube model |
| --- | --- |
| Logical dataset | A cube: `sql_table`, `data_source`, `joins` |
| Measure | `measures`: `type`, `sql`, `filters`, `rolling_window` |
| Field mapping | `dimensions`: `sql`, `type`, `granularities` |
| Mandatory filter | The cube's `sql`, or a filter the service passes as a security filter |
| Technical metric | `measures` of type `number`, and `views` |
| Qualifier of a business metric | A measure with `filters` |
| Time basis | A time dimension |
| Row-level permission | Never in the model: the compile context's security filters |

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

The loop: search before drafting; one object a call, in reference order; on a validation error, read it and repair, a bounded number of times; what still fails becomes a question for the reviewer.

### 5.4 Contract and validation

One meta-model, three artifacts derived from it: the JSON Schema given to a model and to forms; the validator; the storage formats. The validator is one implementation that runs in four places: the workbench (as WebAssembly), the command line, the agent's tools and the release plane.

| Tier | Checks | Needs |
| --- | --- | --- |
| 1 Structure | Required fields, types, controlled values; an unknown field is an error | Nothing; runs in a browser |
| 2 Semantic rules | Every reference resolves to a released object; supported dimensions within applicable dimensions; no qualifier added or removed; a non-additive measure is not summed; no duplicate metric | The asset catalogue |
| 3 Data checks | Compiles for the target engine; dry-runs; the grain key is unique; declared cardinality holds; reconciles with a baseline | An engine |

A candidate passes tiers 1 and 2 before review. An object that computes passes tier 3 before release. An error names the path, the rule and the reason: readable errors are what an agent learns from.

## 6 Release

1. The change unit is approved. Approving content and approving release are two decisions.
2. The dependency closure is computed and released as one unit.
3. Admission checks: meaning and responsibility; implementation and security; delivery and operation.
4. Assets open to agents pass an evaluation on the locked content.
5. A snapshot is generated: the current definitions, the projected Cube model and a digest. It is immutable.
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
| 4 | Plan | Chooses the implementation; resolves available dimensions; checks additivity, cardinality and time alignment |
| 5 | Compile | The existing kernel: model, query and context to SQL and parameters |
| 6 | Push down | Engine adapter: binds parameters, applies session properties, quotas, cancellation |
| 7 | Result and basis | Output limits; status; a number is returned only after its basis is recorded |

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
| Plan | Only authorized technical metrics and datasets are candidates |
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
| Asset repository (object storage) | Asset files and release snapshots, immutable by version | **Authoritative** |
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
| P1 Contract and authoring by people | Meta-model and JSON Schema; three-tier validator, also as WebAssembly; asset repository, index database and change units; projection to the Cube model; command line and a minimal workbench | A person can define the four kinds of asset in the project and pass validation |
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

## 11 Open

| # | Question |
| --- | --- |
| 1 | Whether drafts and change units also live in object storage, or in the index database as this document assumes |
| 2 | The cost of moving the upstream pin, which has not moved since the kernel was built; see the kernel design, 6.9 and 6.10 |
| 3 | Who owns each of the two contracts: the kernel's Cube contract and the semantic meta-model |
| 4 | How the service interfaces of today's compile service merge with the new authoring, release and serving interfaces |
