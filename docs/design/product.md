# Product design

| Item | Value |
| --- | --- |
| Version | 0.2, public edition |
| Date | 2026-12-06 |
| Status | A design for iteration. Nothing of the front end is built. What the pages need behind them, and whether it exists, is in chapter 12. A clickable prototype with made-up data accompanies it (chapter 14) and covers every page described here |
| Scope | The product people use: finding and asking metrics; modeling from tables to analysis views; defining metrics; people and agents authoring together; review and release; deciding who may see what |
| Companion documents | [Semantic layer design](semantic-layer.md), which this product is the face of |

Until now the project was libraries, two services and command lines. This document designs the product on top of them.

**What changed in 0.2**, after the owner's review of 0.1 on 2026-12-06: the whole process from modeling to publishing for datasets and analysis views, which 0.1 had as one row of a table (chapter 5); people and agents defining things together, for every kind of asset (chapter 7); and the product covered to the standard of a production capability, with the pages 0.1 left out: a home with what waits for me, data sources, generated model, lineage, admission checks, the record of a release, requests for access, service accounts, executions by number. The steps of delivery are cut so that the building can be spread over many changes (chapter 13).

## 0 Conclusions first

1. **One product, six workspaces and a home.** Metrics (find and ask), Modeling (from tables to metrics), Changes (drafts and review), Releases (admission and effect), Access (who may see what), Operations. Home is what waits for me.
2. **Nobody writes a file, and nobody writes a Cube model.** Every asset is edited in a form; its text is one click away and is what is reviewed and released. A dataset is projected to a cube and an analysis view to a view, one to one: defining them is how cubes and views are defined here.
3. **A chain, and each link refers only to what is before it.** Table, dimension, dataset, analysis view, business metric, technical metric, baseline. The product shows the chain and refuses a link that has nothing to stand on.
4. **Nothing is in effect without a change unit.** An edit, a grant and a release are each a proposal that somebody else approves, with a record. A change unit holds every asset one modification touches, and they go into effect together.
5. **A person and an agent work on one draft.** The agent proposes a value for a field, says where it got it and how sure it is; the person takes it or leaves it. What an agent wrote is marked until a person confirms it, and what it could not decide it asks. Approving, releasing and granting are not among an agent's tools.
6. **Every number shows what it rests on,** and every refusal says what to change. A number has a number of its own, by which its basis can be read later.
7. **Access is by business metric and by rows.** A grant names metrics and a scope by dimension values. A scope is enforced where the number is computed; a metric that cannot be held to a scope is refused, not answered.
8. **The product adds no logic.** Which implementation answers, what a refusal means, what is valid: decided by the layer below, shown here.

## 1 Who uses it, and for what

### 1.1 Roles

| Role | Is | Comes to |
| --- | --- | --- |
| Analyst | Reads and asks metrics; most users | Find a metric, understand it, get a number and trust it |
| Business owner | Owns what a metric means | Write and maintain dictionary entries; approve definitions |
| Data engineer | Knows the tables | Model datasets and analysis views; configure technical metrics; run data checks |
| Release approver | Decides what goes into effect | Review a change unit; release; put into effect; roll back |
| Domain owner | Owns a business line's data | Grant access: which metrics, which rows |
| Operator | Runs the services | See health, executions, refusals, failures |
| Service account | A BI tool or a back end | Ask metrics for its own users, through the metric service |
| Authoring agent | Not a person: an actor with a list of tools | Draft, validate and propose, for a person who asked it |
| Operations agent | Not a person either | Propose from what it sees running: a baseline that drifted, a common refusal |

One person may hold several roles. A role is held for a business line.

### 1.2 What each must be able to do without help

| Role | The path that has to work end to end |
| --- | --- |
| Analyst | Search → metric page → choose dimensions and a period → number → its basis |
| Business owner | New business metric in a form, or ask the agent to draft it from a document → confirm → submit → see it released |
| Data engineer | Table → dataset → analysis view → technical metric → validate → data checks → submit |
| Release approver | Open a change unit → difference, who wrote what, impact, checks → approve → admission → release → put into effect |
| Domain owner | Grant a group a metric with a scope → see exactly what that group sees → answer a request |

## 2 Principles of the product

| # | Principle | In the product |
| --- | --- | --- |
| 1 | A definition is text, edited as a form | Form and text are two views of one asset; neither can say what the other cannot |
| 2 | Wrong is told at once, where it is | First-tier validation runs in the browser while editing; a finding names its field |
| 3 | A refusal is help | Each refusal code has its own words and a next step |
| 4 | Proposals, not edits | Whatever changes what others see goes through a change unit and a second person |
| 5 | What I see is what I may see | Data is shown only within the viewer's grants. A metric not granted shows its name and definition and nothing of its data |
| 6 | Explain the number | Implementation, definition, release, scope applied, statement: one click from a number, then and later |
| 7 | The same words everywhere | Business metric, technical metric, implementation, release, scope: one meaning each, as in the glossary |
| 8 | Evidence beside the work | What an agent proposes carries its source; who wrote a field is kept with the field |
| 9 | Only what exists can be chosen | A field offers the columns of its table, a view the joins of its datasets, a technical metric the measures of its view |

## 3 Structure

### 3.1 Map of the product

```text
Home          Metrics            Modeling                  Changes            Releases         Access             Operations
├─ Waiting    ├─ Catalogue       ├─ The chain              ├─ Change units    ├─ In review     ├─ Grants          ├─ Services
├─ Ask the    ├─ Metric page     ├─ Data sources, tables   │  ├─ Overview     ├─ Next release  ├─ Requests        ├─ Executions
│  agent      │  ├─ Definition   ├─ Dimension              │  ├─ Difference   │  └─ Admission  ├─ Roles           ├─ Data checks
└─ Proposals  │  ├─ Implement.   ├─ Dataset ─────▶ cube    │  ├─ Who wrote    ├─ Versions      ├─ Service         └─ Agent runs
              │  ├─ Dimensions   ├─ Analysis view ▶ view   │  ├─ Impact       │  ├─ In effect  │  accounts
              │  ├─ Baseline     ├─ Business metric        │  ├─ Data checks  │  └─ Roll back  ├─ View as
              │  └─ History      ├─ Technical metric       │  └─ Discussion   └─ Record of a   └─ Audit
              ├─ Explore         ├─ Baseline               └─ An agent's run     release
              ├─ Basis           ├─ Generated model
              └─ My queries      └─ Lineage and impact
```

A workspace is shown to a person only if one of their roles uses it.

### 3.2 What is on every page

| Element | Shows | Why |
| --- | --- | --- |
| Business line | The line worked in; a switch between those the person has a role in | Assets, releases and grants are by business line |
| Version | The release in effect | A page never mixes two versions |
| Search | Metrics and assets by name, synonym and id, within what the person may see | The first thing most people do |
| Who | The signed-in person, their roles in this line, and their scope in words | Nobody wonders why they see fewer rows |
| Viewing as | A banner when a domain owner looks through another's eyes, or when the actor is an agent | It can never be mistaken for one's own view |

### 3.3 Home

What waits for the person who signed in, by their roles: change units of mine and their state; reviews waiting for me; releases that can be made; requests for access; grants about to end; the metrics I may ask. For those who define, two more: a box to **hand a task to the agent** (7.3), and **proposals** the operations agent raised (7.5).

## 4 Asking metrics

### 4.1 Catalogue

Business metrics of the release in effect: name, definition in a sentence, unit, owner, how many implementations, the dimensions it can be asked by. A metric that is not granted to the person is listed apart with its name and definition and a button to **ask for access**; nothing of its data is shown, and it cannot be opened.

### 4.2 Metric page

| Tab | Shows |
| --- | --- |
| Definition | The dictionary entry: name, definition, formula in words, unit and precision, owner, synonyms, version |
| Implementations | The technical metrics side by side: view, role, priority, freshness, exactness, coverage; **what each computes** as the effective definition; and for an alternative, **its differences from the primary** as computed, beside the deviation its author states |
| Dimensions | The dimensions it can be asked by, and by which implementation; the person's own scope on each |
| Baseline | The values it is reconciled with, their source, and the last check |
| History | Versions of the entry and of its implementations, each with its change unit and release |

The Implementations tab is where "why are there two numbers" is answered before it is asked.

### 4.3 Explore

A person composes a query without knowing its form: the metric is given; dimensions are chosen from those available; a period with a granularity; filters by dimension values; optionally what is needed of freshness and exactness.

- Choices that cannot be answered are not offered. Filter values are those within the person's scope.
- Before running, the page says **which implementation would answer and why**, from the plan. Changing a need shows the choice change.
- The result is a table and a chart, with the unit and precision of the business metric, the execution's number and the scope that was applied.
- A refusal is shown with the reason of every implementation, in words.
- For programs: the query as JSON and as a call of the client.

### 4.4 Basis of a number, and my queries

A panel for any result: the release and its digests; the business metric and its version; the implementation with what it computes; every implementation considered and why each was or was not taken; who asked and the scope that was applied; the query; the statement by fingerprint. **My queries** lists what the person asked, each by its number, and opens the basis of any of them later.

## 5 Modeling: from tables to an analysis view

This is how cubes and views are defined in the product. A logical dataset is projected to one cube and an analysis view to one Cube view; what they hold beyond that (grain, the dimension a field stands for, declared cardinality, mandatory filters) is what validation, data checks and the comparison of implementations rest on, and the kernel's contract has no place for it.

### 5.1 The chain

Modeling opens on the chain: data sources, dimensions, datasets, analysis views, business metrics, technical metrics, baselines, each with how many are released and how many are in a draft. Below it, the drafts in the person's hands, each with how much of it an agent wrote and how much of that is confirmed.

### 5.2 Data sources and tables

Read-only, through a dedicated account that can read structure and nothing else of interest: no row of data is shown, and no credential.

- **A data source**: the engine, what it is, the account that reads it, whether it is reachable.
- **A table**: its columns with type and profile (distinct values, share of nulls), and what the profile suggests: a column that looks like a unique key, a column that looks like a reference to another table, a column classed as sensitive, which cannot become a field.
- What the profile suggests is a suggestion. What a dataset declares is proved by data checks on the engine.
- From a table: **new dataset**, or **let the agent draft it** (7.1).

### 5.3 Dimension

A dimension is what the whole business line means by one way of slicing: fields of datasets declare that they stand for it, so columns of other names in other tables are said to be the same thing. Grants, coverage and baselines are stated by dimensions.

The form: name; type (categorical, entity, time); the values listed here, or where they are governed as master data; and, beside it, the fields that stand for it. A value that occurs in the data and is not listed is told as a finding of the third tier.

### 5.4 Dataset

Five steps, each a tab, in the order a person thinks:

| Step | Asks | Helped by |
| --- | --- | --- |
| 1 Source and grain | The table; which columns identify one row; the time field | The profile: "unique in 12,480 rows", or "only 2 distinct values: it cannot identify a row" |
| 2 Fields | Which columns are fields, and which dimension each stands for | Columns not used yet; sensitive columns cannot be taken |
| 3 Measures | Name, aggregation, column, whether it is additive | Only an aggregate of a column: there is no free SQL, so every technical metric can be expanded and compared |
| 4 Joins | To which dataset, by which column, with which cardinality | Whether the target's grain is that key; if not, a join-key check is needed |
| 5 Rules | Mandatory filters, which no query through the dataset can bypass; whether a query must give a period | — |

Beside the form, always: the findings of tiers 1 and 2; the data checks the dataset will be put to (grain, join keys) and their state; the views that use it; its text; and **its projection: the cube that will be generated**.

### 5.5 Analysis view

- **A root dataset**, where the measures are.
- **The join paths** from it, drawn as a graph. Every path that the declared joins give is listed; a path is taken or not.
- **Along each path taken**, the measures and the fields that the view offers.
- Beside the form: **what the view offers** (each member, where it comes from, the dimension it stands for); **the dimensions it cannot reach**, with what follows ("a metric on this view cannot be asked by them, and a person whose scope is by them cannot use it"); the technical metrics built on it; its text; and **its projection: the Cube view**.
- A dimension reached by two paths is a finding as it happens: grouping by it would have two meanings.

### 5.6 What is generated

A page for the model that the assets of the release in effect generate: the correspondence, and the files.

| Defined | Generated | |
| --- | --- | --- |
| Dataset | One cube, not public | Grain becomes the primary key, fields dimensions, measures measures, joins joins; mandatory filters are written into the cube |
| Analysis view | One Cube view | One join path for each path, with what is taken as its includes |
| Technical metric | A measure on the view | It carries the business metric it implements, so compiled SQL leads back to a definition |
| Business metric, dimension | Not in the Cube model | In the binding file: the implementations of each business metric, the member that stands for each dimension |
| Baseline | Nothing | Read by data checks only |

The files are those a release writes and the compile service reads. Nobody edits them.

### 5.7 Lineage and impact

A graph from tables to business metrics. Choosing a node lights what it depends on and what depends on it, and lists the impact of changing it: the views, technical metrics and business metrics downstream, the groups granted those metrics, and the data checks that have to run again. What is not released yet is drawn apart.

### 5.8 From modeling to publishing

A dataset and a view go the way of every asset, and usually go together:

```text
table ─▶ dataset ─▶ analysis view ─▶ technical metric
            │             │                 │
            └─────────────┴────────┬────────┘
                                   ▼
            one change unit: validated (tiers 1, 2) ─▶ data checks (tier 3)
            ─▶ review: difference, who wrote what, impact ─▶ approved
            ─▶ admission ─▶ release: a version ─▶ put into effect
```

- A change unit holds the dependency closure: a new technical metric on a new view on a new dataset is one change unit of three assets, and they go into effect together or not at all.
- Data checks run on the drafts of the change unit, on the engine: the grain of each dataset, the key of each join, each technical metric against its baseline and against the primary implementation. The report is of exactly these assets; an asset changed afterwards makes it stale.
- The release generates the cubes and views (5.6). A release is not in effect until it is put into effect (9.2).

## 6 Defining metrics

### 6.1 Business metric

A dictionary entry, in words: name, definition, formula in words, unit, precision, owner, synonyms. No table and no SQL. Entries that look alike are shown as a hint while the name is written. Beside the form: its implementations, and its text. A business metric without an implementation can be released into the dictionary and cannot be asked.

### 6.2 Technical metric

An implementation of one business metric on one analysis view.

- **What it implements**, and the **view**. Only the measures the view offers can be chosen as inputs; a filter on an input is structured, by a field of the view.
- **The profile**: role, freshness, exactness and tolerance. **Coverage**: from when, and for which values of which dimensions. **Priority**. **Baseline**.
- Beside the form, computed as it is configured: **the effective definition**, expanded to the aggregates of datasets; **the differences from the primary implementation**; the dimensions it can be asked by; the data checks it will be put to.

### 6.3 Several implementations

A second implementation needs a reason, which is a difference in its profile; one with the same profile and view as the primary is refused. A difference of logic cannot be submitted until the author has stated the deviation in words. A difference of place (another dataset) is left to the data check against the primary.

### 6.4 Baseline

Expected values of one business metric: rows of period, slice by dimension values and value, with where they were copied from. Rows can be pasted from a spreadsheet and read by the agent into rows, which the person confirms one by one. A baseline without a source cannot be saved.

## 7 Working with an agent

The layer embeds no model. An authoring agent is a caller of the same interface the product uses, with a list of tools. The product gives it a place beside every form and marks what it wrote.

### 7.1 One draft, two authors

Every editor has a panel for the agent. Asked, it returns **suggestions**, each for one field:

| A suggestion holds | Example |
| --- | --- |
| The field and the value | Grain: `event_id` |
| Where it got it | "In the profile, `event_id` has 3,920 distinct values in 3,920 rows and no nulls" |
| How sure it is | High, medium |

The person takes or leaves each one. What is taken goes into the form and is marked. Below the suggestions: **the questions it could not decide** ("the stream has reversals; I drafted a mandatory filter that leaves them out; the business owner has to confirm"), and **the tools it called**, in order.

What an agent is asked for differs by kind: a dataset from a table's structure and profile; a view from datasets and their joins; a business metric from a document, with entries that look alike; a technical metric from the definition and the view's measures, reconciled with the primary; whether a dimension's values are all listed; rows of a baseline from a pasted table.

### 7.2 Who wrote what

Every field of a draft keeps who last wrote it: a person, or the agent. What the agent wrote is marked **drafted by the agent, to be confirmed** until a person confirms it, field by field or all at once after reading; then it says who confirmed.

- A change unit cannot be submitted while something an agent wrote is unconfirmed, or a question it left is unanswered.
- The change unit has a tab **Who wrote**: every changed field, its author, and for the agent's the evidence. The reviewer reads the same.
- A change unit says how it was written: by a person, by an agent to be confirmed by a person, or by both.

### 7.3 An agent drafts a whole change

From Home, a person hands the agent a task in words, with where the evidence is. The run is shown as it goes:

```text
search released assets ─▶ read the contract ─▶ read the document ─▶ draft
─▶ validate ─▶ repair (round 1 of at most 3) ─▶ validate ─▶ ask the reviewer ─▶ propose the change
```

It ends in a change unit in draft, with every field marked as the agent's and its questions listed. Submitting it is the person's act, after confirming and answering. A validation error the agent cannot repair in its rounds becomes a question, not a guess.

### 7.4 What an agent cannot do

| Group | Tools |
| --- | --- |
| Learn | Search released assets; describe a source; read the contract of a kind |
| Draft | Draft one asset; attach evidence to a field; ask the reviewer a question |
| Check | Validate; dry-run; reconcile with a baseline |
| Submit | Difference and impact; propose the change |
| Not on the list | **Approve, release, put into effect, grant.** They are not refused to an agent: they are not there |

Signed in as the agent, the product shows this: Modeling and Changes without the buttons that approve, and no Releases or Access at all. An agent reads released assets and structure; it is not granted data.

### 7.5 Proposals from operation

The operations agent watches what runs and proposes: a baseline that drifted beyond its tolerance; a refusal that many callers meet ("asked without a period"); entries that look alike. A proposal is a line on Home with a link to the asset. It changes nothing.

### 7.6 Reviewing what an agent wrote

A reviewer sees, before anything else, how the change unit was written, how many fields the agent drafted and who confirmed them, and the questions with their answers. Admission checks that everything an agent drafted was confirmed by a person (9.1). The author of a change unit, and so the person who confirmed the agent's work, cannot approve it.

## 8 Change units and review

### 8.1 The change unit

The only way to change what is defined. It holds every asset one modification touches.

```text
Draft ──validate──▶ Validated ──submit──▶ In review ──approve──▶ Approved ──release──▶ Released
  ▲                     │                     │
  └──────edit───────────┴──request changes────┘        Withdrawn, Rejected: ends
```

| Tab | Shows |
| --- | --- |
| Overview | What it is for; the assets touched and whether each validates; how it was written; the agent's questions and their answers; what still blocks submitting |
| Difference | Each asset as text: all new, or line by line against what is released |
| Who wrote | 7.2 |
| Impact | The business metrics affected and how; the data checks to run; the groups granted them, and what changes for those scoped by a dimension a new view cannot reach; the cubes and views to be generated again |
| Data checks | The report: passed, failed with what was found, not run with why; and that it is of these assets |
| Discussion | Comments, and the record of who did what |

### 8.2 Validation where the work is

| Tier | Runs | Shown |
| --- | --- | --- |
| 1, one document | In the browser, while editing: the validator of the layer compiled to WebAssembly, the same rules as the server | Beside the form, at once |
| 2, between assets | On the server, on save and on demand | Beside the form, each finding with its field |
| 3, on the data | On an engine, on demand: dry runs, grain, join keys, baseline, primary | As a report. Not run is never shown as passed |

A finding of tiers 1 and 2 blocks saving into a change unit. A hint (an entry that looks alike) does not.

### 8.3 Review

A reviewer's queue by business line. Opening a change unit shows, in this order: what it is for; how it was written; the difference; the impact; validation; the data checks with their date and the assets they are of; the questions. Approve, request changes, or reject, each with a comment. The author cannot approve their own.

## 9 Releasing

### 9.1 Admission

The next release is the approved change units of a line. Before it can be made, admission checks are shown in three groups, each holding or not, with what fails:

| Group | Checks |
| --- | --- |
| Meaning and responsibility | Every business metric has an owner; every change unit was approved by someone else than its author; everything an agent drafted was confirmed by a person |
| Implementation and security | Tiers 1 and 2 pass; the data check report is of the current assets and every check passed; no field is taken from a sensitive column |
| Delivery and operation | Projection succeeds and the generated model compiles; the binding file is generated; the release is a function of the asset files |

### 9.2 Release, in effect, roll back

- A release makes a version. It does not change what is in effect.
- **Putting a version into effect** is its own step, with its own confirmation; **rolling back** is putting an earlier version into effect. Nothing is deleted. Both are in the audit.
- **The record of a release**: who released and when; its change units; the data check report; the digests of the model and the binding file; every asset by its digest, and which are new in this version; a link to what it generated.

## 10 Identity and access

### 10.1 Signing in

A person signs in through the organisation's identity provider (OpenID Connect). The product holds no secret of a person. Users and groups come from the provider; the product keeps what it grants them.

### 10.2 Roles

| May | Analyst | Business owner | Data engineer | Release approver | Domain owner | Operator | Authoring agent |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Read granted metrics and ask them | yes | yes | yes | yes | yes | — | — |
| Read assets, structure and profiles | — | yes | yes | yes | — | — | yes |
| Draft and validate | — | yes | yes | yes | — | — | yes |
| Run data checks | — | — | yes | yes | — | — | yes |
| Propose a change unit | — | yes | yes | yes | — | — | yes |
| Confirm what an agent wrote | — | yes | yes | yes | — | — | — |
| Approve a change unit | — | own domain | — | yes | — | — | — |
| Release, put into effect, roll back | — | — | — | yes | — | — | — |
| Grant and revoke; answer requests | — | — | — | — | yes | — | — |
| View as another | — | — | — | — | yes | — | — |
| See services, executions, failures | — | — | — | — | — | yes | — |

A role says what a person may do; a grant says what data they may see. They are apart: a data engineer's trial computations run under their own grants.

### 10.3 Grants

A grant says: **who** (a user or a group), in **which business line**, may ask **which metrics** (named, or all of the line), within **which rows**.

```text
Grant
  to:       group "Claims, East region"
  line:     property/claims
  metrics:  paid_losses, indemnity_severity
  scope:    region is East
            line_of_business is Motor or Property
  until:    2027-03-31
  by:       the domain owner, with a reason
```

- A scope is stated by dimensions and their values, never by a table or a column. It then holds for every implementation and every engine.
- Several grants of one person add up by metric. For one metric, the scopes of several grants are alternatives: rows any of them allows. Within one grant, the conditions on several dimensions all hold.
- An explicit denial wins over any grant. A grant ends on its date; grants about to end are on the domain owner's Home.
- A grant takes effect when recorded; revoking is immediate. Both are in the audit with who and why.

### 10.4 How a scope reaches a number

| Step | What happens |
| --- | --- |
| The request | The metric service learns who asks from the signed-in session, or from a service account acting for a named person |
| The grant | The person's grants for the metric give the scope, as conditions on dimensions |
| The plan | An implementation is a candidate only if its view has a field for every dimension of the scope. One that cannot be held to the scope is not used |
| The filter | The scope becomes filters beside the query's own, which the query cannot widen |
| The answer | Its basis records who asked and the scope that was applied |
| No candidate | The query is refused, and says the metric cannot be shown within the person's scope |

A person is told their scope. They are not told what lies outside it.

### 10.5 Asking for access

A person asks for a metric from the catalogue, with a reason. The domain owner sees requests on Home and in Access, and answers: a request granted is a grant, with the scope the domain owner gives it (by default the scope the person's group already has). Both answers are in the audit, and the person sees the state of their request.

### 10.6 Seeing what another sees

A domain owner can open Metrics as a named person. Everything is computed under that person's grants, a banner says so on every page, and each such view is in the audit. This is how a grant is checked before it is given, and how "I cannot see it" is answered.

### 10.7 Service accounts

A BI tool or a back end holds a credential of its own and asks **for** a person it names. The product grants the account the right to act for people of given groups. A number asked this way is scoped as that person, and its basis names both. The account itself is granted no data.

## 11 Operations

- **Services**: replicas of both services, the version in effect, computations running against their limit, the data sources and whether they are reachable.
- **Executions**: by number, time, who, metric, implementation and outcome; refusals counted by reason. The commonest refusals are the product's to-do list. An operator sees how calls ended and no number of any metric.
- **Data checks**: the reports of each business line: what passed, what failed, what did not run and why.
- **Agent runs**: each task handed to an agent, the tools it called, and the change unit it left.

## 12 What the pages need behind them

| Page | Needs | State |
| --- | --- | --- |
| Catalogue, metric page | The metrics of a release with their implementations, definitions and differences | Exists: `ListMetrics`, `GetMetric` |
| Explore | The plan of a query; a computation with its basis | Exists: `Check`, `Compute` |
| Explore | The dimensions a query can still use; the values of a dimension | Not built |
| Basis later, my queries | Executions kept, each with a number | Not built |
| Any page in a browser | The services reachable from a browser; a session | Not built: the services speak gRPC with a shared token |
| Who, scope, View as, requests | The caller's identity in every request; grants; scope as filters; the scope in the basis | Not built. The kernel takes security filters and the query cannot widen them; nothing above it passes any |
| Data sources, tables | Structure and profiles read from the engines by a dedicated account; sensitivity classes | Not built |
| Editors of the six kinds | Assets read and written as drafts; the JSON Schema of each kind | The meta-model, its schema and its loader exist. Drafts and an authoring service do not |
| Validation in the browser | The validator as WebAssembly | Not built; the rules exist as a library |
| Validation of tier 2; effective definition; differences | The catalogue's check | Exist as a library; not offered as a service |
| Generated model | The projection of a catalogue to a Cube model and a binding file | Exists as a library and in every release; not offered for a draft |
| Lineage and impact | What refers to what, across kinds | The catalogue resolves references; impact is not computed |
| Data checks from the product | The checks run on request for a draft, their report kept | Exist as a command on asset files; not offered as a service |
| Agent panel, an agent's run | The authoring tools as an interface an agent calls; suggestions with evidence | Not built. The validator, the dry run and reconciliation that the tools wrap exist |
| Who wrote | The author of each field of a draft; confirmation | Not built |
| Change units, review | Change units with states, comments and a record | Not built |
| Admission, release | A release from approved change units; the check report required | The release and its gate exist as a command, on asset files. Admission as a list does not |
| In effect, roll back | A version in effect for a line; switching | Not built |
| Access | Users and groups from the provider; grants; requests; service accounts; audit | Not built |
| Operations | Counters and logs of the services | Counters exist; executions and agent runs are not kept |

## 13 Delivered in steps

Each step serves those who ask and those who define together, as the owner decided, and each is usable by itself.

| Step | Those who ask get | Those who define get | Behind it |
| --- | --- | --- | --- |
| F1 Read and trust | Sign-in; catalogue; metric page with implementations compared; Explore with plan, result and basis | The chain, read-only: every asset of the release as form and text; the generated model; lineage | A browser gateway and sessions; identity in requests; assets and projection of a release as a service |
| F2 Scoped and proposed | Grants and row scope enforced; my scope; View as; asking for access | The six kinds edited in forms, with tiers 1 and 2 as you edit; change units; review | Grants, requests and audit; scope as filters; an authoring service with drafts; the validator as WebAssembly |
| F3 Checked and released | The version in effect; history of a metric | Data sources and profiles; data checks run and shown; impact; admission; release, in effect, roll back | Metadata and profiles; checks and release as services; a version in effect |
| F4 With an agent, and recorded | Basis of any past number; my queries | The agent beside every form; who wrote what; an agent drafting a change; proposals | The authoring tools; provenance in drafts; execution records |
| F5 Run | — | — | Operations pages; service accounts; periodic review |

The building can be spread. These parts depend on each other only where the table says, and each is a change of its own:

| Part | Needs first | Unblocks |
| --- | --- | --- |
| Front-end shell: frame, routing, sign-in, the read-only pages | Gateway and session | Every page |
| Gateway and session: the services from a browser | — | The shell |
| Identity in requests; grants; scope as security filters; scope in the basis | Gateway | Scoped Metrics, Access |
| Assets and projection of a release, as a read service | — | The chain, generated model, lineage in F1 |
| Authoring service: drafts, change units, states, comments | Identity | Editors, Changes, review |
| Validator as WebAssembly | — | Tier 1 in the browser |
| Metadata and profile reader | Connections | Data sources, the helpers of the dataset editor |
| Data checks as a service, on drafts | Authoring service | Checks tab, admission |
| Release as a service; admission; version in effect | Authoring service | Releases |
| Execution records | Identity | My queries, basis later, Operations |
| Authoring tools for an agent; provenance | Authoring service | Chapter 7 |

## 14 The prototype

`docs/design/prototype/index.html`, opened in a browser, with no server and made-up data. It is for deciding how pages read and flow, not a start of the front end's code.

- It has every workspace and every page of chapters 3 to 11.
- A switch at the top signs in as one of six people, or as the authoring agent, so that roles, grants and row scope can be seen to change what each sees.
- Numbers are computed in the page from a few made-up rows, so a scope, a grant or a version put into effect visibly changes them. Validation findings, effective definitions, differences and generated cubes and views are computed from what is in the forms.
- There is no model behind it: what the agent says is written beforehand, and the prototype says so where it shows it.
- What it shows that is not built is everything; chapter 12 says what stands behind each page today.

## 15 Decisions and open questions

Decided by the owner on 2026-12-06:

| # | Decision |
| --- | --- |
| 1 | A person is authenticated by an identity provider outside the product. Roles, the metrics a person may ask and their row-level scope are granted inside the product |
| 2 | The product design is this document and a clickable prototype, iterated together |
| 3 | The first version serves those who ask metrics and those who define them at once |
| 4 | The design covers the whole process from modeling to publishing for datasets and analysis views |
| 5 | The prototype shows agents and people defining things together, for metrics, datasets, views and the rest |
| 6 | The prototype covers the product as comprehensively as possible, to the standard of a production capability; the building can be spread |

Open:

| # | Question |
| --- | --- |
| 1 | Where drafts and change units are kept: as files beside the assets in the repository, or in a database with the repository as the authority for what is released |
| 2 | Whether a grant needs a second person, as a change to a definition does |
| 3 | Whether a scope may also be stated on a time dimension ("the last two years only") |
| 4 | A metric that is not granted is listed with its name and definition and can be asked for, as 0.2 designs it. To confirm: whether a name and a definition may be shown to everyone of a business line |
| 5 | Whether confirming what an agent wrote is one act for a whole asset or has to be field by field |
| 6 | Which languages the product speaks first |
| 7 | The front end's own technology; nothing in this design depends on it |
