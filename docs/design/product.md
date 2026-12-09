# Product design

| Item | Value |
| --- | --- |
| Version | 0.9, public edition |
| Date | 2026-12-09 |
| Status | A design for iteration. Nothing of the front end is built. What the pages need behind them, and whether it exists, is in chapter 12. A clickable prototype with made-up data accompanies it (chapter 14) and covers every page described here |
| Scope | The product people use: finding and asking metrics; a catalog in which datasets, analysis views and metrics are modeled; an assistant beside the work; review and release; deciding who may see what |
| Companion documents | [Semantic layer design](semantic-layer.md), which this product is the face of |

Until now the project was libraries, two services and command lines. This document designs the product on top of them.

**What changed in 0.3**, after the owner's review of 0.2 on 2026-12-07. The review found that the pages did not read as a product in which AI is native, and that they looked made by one: display type, seals, cards, and a mark of the agent on everything. The product is planned again with a data platform's workspace, Databricks', as the reference (3.4): a sidebar, a search, a catalog with one page for each object, one editor with a form and its text, and an assistant docked beside the work that proposes changes as differences. The look is plain. And one decision narrows the assistant: it works on the authoring side only, and a number is never asked in words.

0.5 records the owner's decisions on the nine questions that were open (chapter 15) and writes each where it belongs. 0.4 stated, in 5.6 and 5.7, which of the two models a person works in and which one lineage is read from.

0.6 says, in chapters 12 and 13, what will stand behind the catalog's pages: a read-only service for the assets of a release, with the tree of objects, the page of an object, the generated model and lineage ([Semantic layer design](semantic-layer.md), 7.4). It is designed and not built.

0.7 records that the read service of [Semantic layer design](semantic-layer.md) 7.4 is built: `pp-semantic-catalogue` and the process `ppcube-catalogue-service`. Chapters 12 and 13 say where it now stands behind the catalog's pages, and what is still missing.

0.8 records the design of what a browser talks to: the gateway and the session of [Semantic layer design](semantic-layer.md) 7.5, with the four choices of chapter 15. It is designed and not built.

0.9 records that the gateway is built: `pp-semantic-gateway` and the process `ppcube-gateway`, with the API alone and no front end yet. Chapters 12 and 13 say so.

0.2, a day earlier, had added the whole process from modeling to publishing for datasets and analysis views, people and agents defining things together, and the pages 0.1 left out. All of that stays; where it sits and how it looks is what changed.

## 0 Conclusions first

1. **One workspace.** A sidebar, a search, and a page for each thing. Catalog is where everything defined lives; Metrics and Query history are for asking; Changes, Releases, Data checks and Access govern; Operations runs it.
2. **Nobody writes a file, and nobody writes a Cube model.** Every asset has one editor with two views, a form and its text; the text is what is reviewed and released. A dataset is projected to a cube and an analysis view to a view, one to one: defining them is how cubes and views are defined here.
3. **A chain, and each link refers only to what is before it.** Table, dimension, dataset, analysis view, business metric, technical metric, baseline. The product shows the chain and refuses a link that has nothing to stand on.
4. **Nothing is in effect without a change unit.** An edit, a grant and a release are each a proposal that somebody else approves, with a record. A change unit holds every asset one modification touches, and they go into effect together.
5. **An assistant is beside the work, not a place to go.** A panel docked beside any authoring page knows the object on the page, calls tools, and proposes changes as differences that a person accepts or rejects one by one. What it wrote and nobody has read stays marked, and cannot be submitted. Approving, releasing and granting are not among its tools, and it answers no number: asking a metric is a structured query.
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
| Agent outside the product | Not a person: an actor with a list of tools, through the authoring interface | Draft, validate and propose, for a person who asked it |
| The assistant | Not a role: a capability of the product for those who define | Draft, explain and repair, beside the page (chapter 7) |

One person may hold several roles. A role is held for a business line.

### 1.2 What each must be able to do without help

| Role | The path that has to work end to end |
| --- | --- |
| Analyst | Search → metric page → choose dimensions and a period → number → its basis |
| Business owner | New business metric in the editor, or hand the assistant a document to draft it from → confirm → submit → see it released |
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
| 8 | Evidence beside the work | What the assistant proposes carries its source; who wrote a field is kept with the field |
| 9 | Only what exists can be chosen | A field offers the columns of its table, a view the joins of its datasets, a technical metric the measures of its view |
| 10 | The assistant works where the work is | A panel beside the page, on the object of the page; a description suggested in place; a repair beside a finding. It has no page of its own and nothing is decorated for it |
| 11 | Asking is structured | A number is asked by choosing a metric, dimensions and a period. No model stands between a question and a number |
| 12 | Plain | One accent colour, dense tables, short words. A page says what a thing is and what can be done with it; the reasons are in this document |

## 3 Structure

### 3.1 Map of the product

```text
┌ top bar: business line · search · version in effect · Assistant · who ─────────────────────────────┐
│ + New          │                                                                 │                 │
│ Home           │  Catalog                         a page for each object         │  Assistant      │
│ Recents        │  ├─ Data sources, tables         ├─ Overview                    │  (docked, on    │
│ Catalog        │  ├─ Dimensions                   ├─ Definition                  │  the object of  │
│ Analysis       │  ├─ Datasets ──────▶ cube        ├─ Permissions                 │  the page)      │
│  ├─ Metrics    │  ├─ Analysis views ▶ view        ├─ Lineage                     │                 │
│  └─ Query      │  ├─ Business metrics             ├─ Quality                     │  context        │
│     history    │  ├─ Technical metrics            ├─ Generated model             │  tools called   │
│ Governance     │  ├─ Baselines                    └─ History                     │  differences    │
│  ├─ Changes    │  ├─ Generated model                                             │  to accept      │
│  ├─ Releases   │  └─ Lineage                      the editor of an asset         │  questions      │
│  ├─ Data checks│                                  ├─ form ◀──▶ text              │                 │
│  └─ Access     │                                  └─ problems                    │                 │
│ Operations     │                                                                 │                 │
└────────────────┴─────────────────────────────────────────────────────────────────┴─────────────────┘
```

An entry of the sidebar is shown to a person only if one of their roles uses it.

### 3.2 What is on every page

| Element | Shows | Why |
| --- | --- | --- |
| Business line | The line worked in; a switch between those the person has a role in | Assets, releases and grants are by business line |
| Search | Metrics and assets by name, synonym and id, within what the person may see | The first thing most people do |
| Version | The release in effect | A page never mixes two versions |
| Assistant | Opens the panel, for those who define | It is reachable from any authoring page and belongs to none |
| Who | The signed-in person, their roles in this line, and their scope in words | Nobody wonders why they see fewer rows |
| New | What the person may create: a dataset from a table, a view, a metric, a dimension, a baseline | One place to start anything |
| Viewing as | A bar when a domain owner looks through another's eyes, or when the actor is an agent | It can never be mistaken for one's own view |

The header of a page is the same everywhere: where it is, the name of the thing, its state as a tag, and on the right what can be done with it.

### 3.3 Home

What waits for the person who signed in, by their roles, as tables: change units of mine and their state; reviews waiting for me; releases that can be made; requests for access; grants about to end; the metrics I may ask; what I opened last. For those who define, a line at the top hands the assistant a task in words (7.3). An analyst's way in is the search and the list of metrics, not a conversation.

### 3.4 What is taken from the reference, and what is not

The reference is the workspace of Databricks, read from its public documentation. Its names, icons and brand are not used.

| In the reference | Here | |
| --- | --- | --- |
| Sidebar in groups, search at the top, a menu for new things | The same frame | Replaces the workspaces of 0.2 |
| Catalog Explorer: a tree, and one page for each object with tabs | Catalog (5.1) | The chain, the lists, lineage and the generated model of 0.2 are in it |
| The editor of a metric view: a form and its YAML, joins, fields and measures | One editor for datasets, analysis views and technical metrics (5.4) | Replaces the five steps of 0.2 |
| A description suggested for an object or a column, to accept or edit | The same, for descriptions of assets and of fields (7.5) | Replaces the cards of suggestions |
| An assistant in a side panel that works as an agent, with fixes beside errors and commands | The assistant (chapter 7) | Replaces the page of an agent's run |
| Permissions as a tab of an object, with a dialog to grant | The same on a metric, with rows as a scope (10.3) | Access keeps the overview, requests and audit |
| Findings from operation with a repair proposed | Findings (7.5, chapter 11) | |
| Asking data in words; spaces tuned for it; dashboards; notebooks; compute; a marketplace | Not taken | The owner decided that conversation is for authoring only; the rest is outside a semantic layer |

What is this product's own stays: change units and review, admission, release and effect, the basis of a number, how a scope reaches a number, and that what an assistant or an agent wrote is confirmed by a person.

## 4 Asking metrics

### 4.1 Metrics

Business metrics of the release in effect, as a table: name, definition, unit, owner, how many implementations, the dimensions it can be asked by, and the person's own scope. A metric that is not granted to the person is listed apart with its name and definition and a button to **ask for access**; nothing of its data is shown, and it cannot be opened. "The person" here is a member of the business line: someone with a role or a grant in it. A metric marked **restricted** (6.1) is not listed for those it is not granted to, and a search does not find it: its name alone would tell.

### 4.2 Metric page

| Tab | Shows |
| --- | --- |
| Overview | The dictionary entry: definition, formula in words, unit and precision, synonyms; its implementations in a table; beside it the owner, the version and the person's scope |
| Implementations | The technical metrics side by side: view, role, priority, freshness, exactness, coverage; **what each computes** as the effective definition; and for an alternative, **its differences from the primary** as computed, beside the deviation its author states |
| Dimensions | The dimensions it can be asked by, and by which implementation; the person's own scope on each |
| Baseline | The values it is reconciled with, their source, and the last check |
| Permissions | For a person, their scope and how it is granted. For a domain owner, the grants of this metric, with a dialog to grant (10.3) |
| History | Versions of the entry and of its implementations, each with its change unit and release |

The Implementations tab is where "why are there two numbers" is answered before it is asked.

### 4.3 Explore

A person composes a query without knowing its form and without writing a sentence: the choices are on the left, the plan and the result on the right. The metric is given; dimensions are chosen from those available; a period with a granularity; filters by dimension values; optionally what is needed of freshness and exactness.

- Choices that cannot be answered are not offered. Filter values are those within the person's scope.
- Before running, the page says **which implementation would answer and why**, from the plan. Changing a need shows the choice change.
- The result is a table and a chart, with the unit and precision of the business metric, the execution's number and the scope that was applied.
- A refusal is shown with the reason of every implementation, in words.
- For programs: the query as JSON and as a call of the client.

### 4.4 Basis of a number, and query history

A panel for any result: the release and its digests; the business metric and its version; the implementation with what it computes; every implementation considered and why each was or was not taken; who asked and the scope that was applied; the query; the statement by fingerprint. **Query history** lists what the person asked, each by its number, and opens the basis of any of them later.

## 5 The catalog: from tables to an analysis view

This is how cubes and views are defined in the product. A logical dataset is projected to one cube and an analysis view to one Cube view; what they hold beyond that (grain, the dimension a field stands for, declared cardinality, mandatory filters) is what validation, data checks and the comparison of implementations rest on, and the kernel's contract has no place for it.

### 5.1 The catalog, and the page of an object

The catalog is a tree of a business line: data sources and their tables, then dimensions, datasets, analysis views, business metrics, technical metrics and baselines, in the order of the chain, then the generated model and lineage. What is not released yet carries a dot. Its first page counts each kind, says what each generates, and lists the drafts with how much of each waits to be confirmed.

Every object has one page with the same header and the same tabs, of which a kind has those that apply:

| Tab | Shows |
| --- | --- |
| Overview | The description; what the object is made of (a dataset's fields, measures and joins; a view's members and the dimensions it cannot reach; a technical metric's effective definition and profile); beside it: owner, state, version, file, draft, what uses it |
| Definition | Its text as released, and the text of the draft when there is one |
| Permissions | For a business metric: who is granted it and within which rows |
| Lineage | The graph with this object chosen, and what changing it affects (5.7) |
| Quality | The data checks it is put to, their result and when they ran |
| Generated model | For a dataset the cube, for a view the Cube view (5.6) |
| History | The versions it is in and the change units that touched it |

**Edit** opens the editor of the object. An editor is one page for every kind: the form, a switch to its text, the findings of validation as a list of problems at the foot, and one button that saves the draft into a change unit.

The text can be edited as well as read, and the form follows it; a key the contract does not have is a finding of the first tier, since neither view may say what the other cannot. This comes in two steps: first the form is edited, the text is read, and a whole text can be pasted or uploaded to become a draft; then the text is edited in place, checked as it is typed.

### 5.2 Data sources and tables

Read-only, through a dedicated account that can read structure and nothing else of interest: no row of data is shown, and no credential.

- **A data source**: the engine, what it is, the account that reads it, whether it is reachable.
- **A table**: its columns with type and profile (distinct values, share of nulls), and what the profile suggests: a column that looks like a unique key, a column that looks like a reference to another table, a column classed as sensitive, which cannot become a field.
- What the profile suggests is a suggestion. What a dataset declares is proved by data checks on the engine.
- From a table: **Create**, a dataset, or a dataset drafted by the assistant (7.1).

### 5.3 Dimension

A dimension is what the whole business line means by one way of slicing: fields of datasets declare that they stand for it, so columns of other names in other tables are said to be the same thing. Grants, coverage and baselines are stated by dimensions.

The editor: name; type (categorical, entity, time); the values listed here, or where they are governed as master data; and, beside it, the fields that stand for it. A value that occurs in the data and is not listed is told as a finding of the third tier.

### 5.4 Dataset

One page, in the order a person thinks:

| Section | Asks | Helped by |
| --- | --- | --- |
| Source | The table; which columns identify one row; the time field | The profile: "unique in 12,480 rows", or "only 2 distinct values: it cannot identify a row" |
| Joins | To which dataset, by which column, with which cardinality | Whether the target's grain is that key; if not, a join-key check is needed |
| Fields | Which columns are fields, which dimension each stands for, and a description | Columns not used yet; sensitive columns cannot be taken; descriptions suggested in place (7.5) |
| Measures | Name, aggregation, column, whether it is additive | Only an aggregate of a column: there is no free SQL, so every technical metric can be expanded and compared |
| Filters | Mandatory filters, which no query through the dataset can bypass; whether a query must give a period | — |

Beside the form: the data checks the dataset will be put to (grain, join keys); the views that use it; and **the cube that will be generated**. At the foot, the problems: each finding with its tier and its field, and a repair where the assistant can propose one. The switch at the top shows the same definition as text.

### 5.5 Analysis view

- **A root dataset**, where the measures are.
- **The join paths** from it, drawn as a graph. Every path that the declared joins give is listed; a path is taken or not.
- **Along each path taken**, the measures and the fields that the view offers.
- Beside the form: **the members the view offers** (each member, where it comes from, the dimension it stands for); **the dimensions it cannot reach**, with what follows ("a metric on this view cannot be asked by them, and a person whose scope is by them cannot use it"); the technical metrics built on it; and **the Cube view that will be generated**.
- A dimension reached by two paths is a finding as it happens: grouping by it would have two meanings.

### 5.6 What is generated

A page of the catalog for the model that the assets of the release in effect generate: the correspondence, and the files. The cube of one dataset and the view of one analysis view are also a tab of theirs.

The product has two models and shows which is which. What a person edits, reviews, governs and searches is the semantic model. The Cube model is what a release compiles it to, for the kernel to translate queries to SQL; it is made at release, kept unchanged with the version, and nobody needs to know it to define or to ask. It is shown read-only, so that a definition can be checked against what was generated from it.

| Defined | Generated | |
| --- | --- | --- |
| Dataset | One cube, not public | Grain becomes the primary key, fields dimensions, measures measures, joins joins; mandatory filters are written into the cube |
| Analysis view | One Cube view | One join path for each path, with what is taken as its includes |
| Technical metric | A measure on the view | It carries the business metric it implements, so compiled SQL leads back to a definition |
| Business metric, dimension | Not in the Cube model | In the binding file: the implementations of each business metric, the member that stands for each dimension |
| Baseline | Nothing | Read by data checks only |

The files are those a release writes and the compile service reads. Nobody edits them.

### 5.7 Lineage and impact

A graph from tables to business metrics, as a page of the catalog and as a tab of every object. Choosing a node lights what it depends on and what depends on it, and lists the impact of changing it: the views, technical metrics and business metrics downstream, the groups granted those metrics, and the data checks that have to run again. What is not released yet is drawn apart.

Lineage is read from the semantic model, not from the generated one: only there are the business metric, the dimension and the baseline, and only there does a technical metric sit where it was defined. It reaches the columns of a table without parsing SQL, because a dataset names them and a measure is an aggregate of one column.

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

A dictionary entry, in words: name, definition, formula in words, unit, precision, owner, synonyms. No table and no SQL. Entries that look alike are shown as a hint among the problems. Beside the form: its implementations. A business metric without an implementation can be released into the dictionary and cannot be asked. An entry can be marked **restricted**: then those it is not granted to do not see even its name and definition (4.1). The mark is part of the entry and changes through a change unit.

### 6.2 Technical metric

An implementation of one business metric on one analysis view.

- **What it implements**, and the **view**. Only the measures the view offers can be chosen as inputs; a filter on an input is structured, by a field of the view.
- **The profile**: role, freshness, exactness and tolerance. **Coverage**: from when, and for which values of which dimensions. **Priority**. **Baseline**.
- Beside the form, computed as it is configured: **the effective definition**, expanded to the aggregates of datasets; **the differences from the primary implementation**; the dimensions it can be asked by; the data checks it will be put to.

### 6.3 Several implementations

A second implementation needs a reason, which is a difference in its profile; one with the same profile and view as the primary is refused. A difference of logic cannot be submitted until the author has stated the deviation in words. A difference of place (another dataset) is left to the data check against the primary.

### 6.4 Baseline

Expected values of one business metric: rows of period, slice by dimension values and value, with where they were copied from. Rows can be pasted from a spreadsheet and read by the assistant into rows, which the person accepts one by one. A baseline without a source cannot be saved.

## 7 The assistant

The layer embeds no model. The assistant is a part of the product, on the authoring side: it calls the same authoring interface the editors use, with a list of tools. An agent outside the product is a caller of that interface too, and an actor of its own (7.4). Neither stands between a question and a number: the metric service calls no model, and the product asks it only structured queries.

### 7.1 A panel beside the page

The assistant opens from the top bar as a panel docked on the right of any authoring page. It does not take the person away from the work.

| Part | Is |
| --- | --- |
| Context | The object of the page: an asset, a table, a change unit. What is asked is about it |
| Two ways of working | **Agent**: it calls tools and proposes changes. **Chat**: it answers and changes nothing |
| Commands | Draft, explain, repair, reconcile; or a task in words |
| Tools called | Shown as they are called, then folded: "called 6 tools" |
| Differences | Each proposed change is one field of one asset, shown as a line added, with where it got it and how sure it is. **Accept** or **Reject**, one by one or all |
| Questions | What it could not decide, for the person: "the stream has reversals; I drafted a mandatory filter that leaves them out; the business owner has to confirm" |

What it drafts differs by kind: a dataset from a table's structure and profile; a view from datasets and their joins; a business metric from a document, with entries that look alike; a technical metric from the definition and the view's measures; whether a dimension's values are all listed; rows of a baseline from a pasted table. Reconciling shows a technical metric against the primary, period by period. A business line and a person can each give it instructions it keeps to: how measures are named, what a description looks like.

### 7.2 Who wrote what

Every field of a draft keeps who last wrote it: a person, or the assistant, or an agent.

- A difference a person **accepts** in the panel is the assistant's, confirmed by that person: they read it to accept it.
- What the assistant or an agent wrote without anyone reading it, as when it drafts a whole change, is marked **drafted, to be confirmed**, in the editor beside the field and nowhere else; confirmed, the mark is gone.
- A change unit cannot be submitted while something is unconfirmed, or a question is unanswered.
- Confirming follows how sure the assistant was. What it was sure of can be confirmed together, on a page that lists each field with its evidence. What it was less sure of, and a field with a question still open, is confirmed one by one. Either way each field records who confirmed it and when.
- The change unit has a tab **Who wrote**: every changed field, its author and for the assistant the model and its version, how sure it was, who confirmed, and the evidence. The reviewer reads the same.

### 7.3 The assistant drafts a whole change

From Home, a person hands the assistant a task in words, with where the evidence is. The panel shows the run as it goes:

```text
search released assets ─▶ read the contract ─▶ read the document ─▶ draft
─▶ validate ─▶ repair (round 1 of at most 3) ─▶ validate ─▶ ask the reviewer ─▶ propose the change
```

It ends in a change unit in draft, with every field marked to be confirmed and its questions listed. Submitting it is the person's act, after confirming and answering. A validation error it cannot repair in its rounds becomes a question, not a guess.

### 7.4 What the assistant and an agent cannot do

| Group | Tools |
| --- | --- |
| Learn | Search released assets; describe a source; read the contract of a kind |
| Draft | Draft one asset; attach evidence to a field; ask the reviewer a question |
| Check | Validate; dry-run; reconcile with a baseline or with the primary |
| Submit | Difference and impact; propose the change |
| Not on the list | **Approve, release, put into effect, grant.** They are not refused: they are not there |
| Not its work | **Answer a number.** It reads released assets and structure, and is granted no data |

**The model is the deployer's.** The product defines what it needs of a model, messages and calls of tools, and names none; whoever deploys it connects a model they are allowed to use, one of their own included, and changing it changes nothing of the product. The assistant is a service of its own on the authoring side, apart from the metric service, and holds no credential to query an engine. What goes to the model is the structure and profile of tables, released definitions, and documents a person attached; **no row of data** goes to it. Each draft records the model and its version. Where no model is configured there is no assistant, and the rest of the product is as it is.

An agent outside the product signs in as an actor of its own. The product shows it what it can do by what is there: Catalog and Changes without the buttons that approve, no Releases or Access, and no assistant, since it is one.

### 7.5 In place, and from operation

- **A description** of an asset that has none is suggested where it would stand: accept, edit and accept, or dismiss. The same for the fields of a dataset, each to accept or ignore.
- **A repair** is offered beside a finding of validation where the assistant has grounds for one, as a difference to accept. Where the decision is a person's, such as the words of a deviation, it says so.
- **Findings** from what runs are listed in Operations: a baseline that drifted beyond its tolerance; a refusal that many callers meet; entries that look alike. Where a change would help, the assistant drafts it in the editor as a difference. A finding changes nothing.

### 7.6 Reviewing what the assistant wrote

A reviewer sees, before anything else, how the change unit was written, how many fields the assistant drafted and who confirmed them, and the questions with their answers. Admission checks that everything it drafted was confirmed by a person (9.1). The author of a change unit, and so the person who confirmed the assistant's work, cannot approve it.

## 8 Change units and review

### 8.1 The change unit

The only way to change what is defined. It holds every asset one modification touches. Drafts, change units, their comments and the record of who approved are working state, kept in a database; the asset repository stays the authority for what is released, and a release writes the assets of its change units there as files. A change unit can be exported as its asset files and brought back, so a command line, a script or an agent can work on it as on any files.

```text
Draft ──validate──▶ Validated ──submit──▶ In review ──approve──▶ Approved ──release──▶ Released
  ▲                     │                     │
  └──────edit───────────┴──request changes────┘        Withdrawn, Rejected: ends
```

| Tab | Shows |
| --- | --- |
| Overview | The assets touched, whether each validates and what waits to be confirmed; the assistant's questions and their answers; what still blocks submitting; beside it what it is for and how it was written |
| Difference | Each asset as text: all new, or line by line against what is released |
| Who wrote | 7.2 |
| Impact | The business metrics affected and how; the data checks to run; the groups granted them, and what changes for those scoped by a dimension a new view cannot reach; the cubes and views to be generated again |
| Data checks | The report: passed, failed with what was found, not run with why; and that it is of these assets |
| Discussion | Comments, and the record of who did what |

### 8.2 Validation where the work is

| Tier | Runs | Shown |
| --- | --- | --- |
| 1, one document | In the browser, while editing: the validator of the layer compiled to WebAssembly, the same rules as the server | Among the problems of the editor, at once |
| 2, between assets | On the server, on save and on demand | Among the problems, each finding with its field |
| 3, on the data | On an engine, on demand: dry runs, grain, join keys, baseline, primary | As a report, on the change unit, on the Quality tab of an object and under Data checks. Not run is never shown as passed |

A finding of tiers 1 and 2 blocks saving into a change unit. A hint (an entry that looks alike) does not.

### 8.3 Review

A reviewer's queue by business line. Opening a change unit shows, in this order: what it is for; how it was written; the difference; the impact; validation; the data checks with their date and the assets they are of; the questions. Approve, request changes, or reject, each with a comment. The author cannot approve their own.

## 9 Releasing

### 9.1 Admission

The next release is the approved change units of a line. Before it can be made, admission checks are shown in three groups, each holding or not, with what fails:

| Group | Checks |
| --- | --- |
| Meaning and responsibility | Every business metric has an owner; every change unit was approved by someone else than its author; everything the assistant or an agent drafted was confirmed by a person |
| Implementation and security | Tiers 1 and 2 pass; the data check report is of the current assets and every check passed; no field is taken from a sensitive column |
| Delivery and operation | Projection succeeds and the generated model compiles; the binding file is generated; the release is a function of the asset files |

### 9.2 Release, in effect, roll back

- A release makes a version. It does not change what is in effect.
- **Putting a version into effect** is its own step, with its own confirmation; **rolling back** is putting an earlier version into effect. Nothing is deleted. Both are in the audit.
- **The record of a release**: who released and when; its change units and who approved each, written into the record so that the repository alone says who approved what; the data check report; the digests of the model and the binding file; every asset by its digest, and which are new in this version; a link to what it generated.

## 10 Identity and access

### 10.1 Signing in

A person signs in through the organisation's identity provider (OpenID Connect). The product holds no secret of a person. Users and groups come from the provider; the product keeps what it grants them.

### 10.2 Roles

| May | Analyst | Business owner | Data engineer | Release approver | Domain owner | Operator | Agent outside |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Read granted metrics and ask them | yes | yes | yes | yes | yes | — | — |
| Read assets, structure and profiles | — | yes | yes | yes | — | — | yes |
| Draft and validate | — | yes | yes | yes | — | — | yes |
| Run data checks | — | — | yes | yes | — | — | yes |
| Propose a change unit | — | yes | yes | yes | — | — | yes |
| Use the assistant; confirm what it or an agent wrote | — | yes | yes | yes | — | — | — |
| Approve a change unit | — | own domain | — | yes | — | — | — |
| Release, put into effect, roll back | — | — | — | yes | — | — | — |
| Grant and revoke; answer requests | — | — | — | — | yes | — | — |
| View as another | — | — | — | — | yes | — | — |
| See services, executions, failures | — | — | — | — | — | yes | — |

A role says what a person may do; a grant says what data they may see. They are apart: a data engineer's trial computations run under their own grants.

### 10.3 Grants

A grant is made in a dialog, from Access or from the Permissions tab of a metric. It says: **who** (a user or a group), in **which business line**, may ask **which metrics** (named, or all of the line), within **which rows**.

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

- A scope is stated by dimensions and their values, never by a table or a column. It then holds for every implementation and every engine. It is not stated by time: a window that moves makes an answer depend on when it is asked, and one that cuts into an accumulated period gives a wrong number.
- Several grants of one person add up by metric. For one metric, the scopes of several grants are alternatives: rows any of them allows. Within one grant, the conditions on several dimensions all hold.
- An explicit denial wins over any grant. A grant ends on its date; grants about to end are on the domain owner's Home.
- A grant is one domain owner's act, held by the audit and by its date. It needs a second domain owner in three cases: a grant to oneself or to one's own group; the right of a service account to act for groups (10.7); and every grant of a business line that has asked for it. Until the second approves, such a grant is not in effect.
- A grant takes effect when recorded, or when the second approves; revoking is one person's act and immediate. All are in the audit with who and why.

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

A person asks for a metric from the list of metrics, with a reason. The domain owner sees requests on Home and in Access, and answers: a request granted is a grant, with the scope the domain owner gives it (by default the scope the person's group already has). Both answers are in the audit, and the person sees the state of their request.

### 10.6 Seeing what another sees

A domain owner can open Metrics as a named person. Everything is computed under that person's grants, a banner says so on every page, and each such view is in the audit. This is how a grant is checked before it is given, and how "I cannot see it" is answered.

### 10.7 Service accounts

A BI tool or a back end holds a credential of its own and asks **for** a person it names. The product grants the account the right to act for people of given groups. A number asked this way is scoped as that person, and its basis names both. The account itself is granted no data.

## 11 Operations

- **Services**: replicas of both services, the version in effect, computations running against their limit, the data sources and whether they are reachable.
- **Executions**: by number, time, who, metric, implementation and outcome; refusals counted by reason. An operator sees how calls ended and no number of any metric.
- **Assistant runs**: each task handed to the assistant, who handed it, how many tools it called, and the change unit it left.
- **Findings**: what running shows that a definition could answer (7.5). The commonest refusals are the product's to-do list.

Reports of data checks are under Governance, by change unit and by version, since they decide what may be released.

## 12 What the pages need behind them

| Page | Needs | State |
| --- | --- | --- |
| Metrics, metric page | The metrics of a release with their implementations, definitions and differences | Exists: `ListMetrics`, `GetMetric` |
| Explore | The plan of a query; a computation with its basis | Exists: `Check`, `Compute` |
| Explore | The dimensions a query can still use; the values of a dimension | Not built |
| Basis later, query history | Executions kept, each with a number | Not built |
| Any page in a browser | The services reachable from a browser; a session | Built: the gateway and the session of semantic layer 7.5, as `ppcube-gateway`. It serves the API alone until there is a front end to serve |
| Who, scope, View as, requests | The caller's identity in every request; grants; scope as filters; the scope in the basis | Not built. The kernel takes security filters and the query cannot widen them; nothing above it passes any |
| Catalog: data sources, tables | Structure and profiles read from the engines by a dedicated account; sensitivity classes | Not built |
| Catalog: dimensions, datasets, views, metrics, baselines | The assets of a release, each with its definition, what the catalogue derives for it and the entries of the release's check report about it; the versions of a line | Exists: `ListReleases`, `ListObjects`, `GetObject` of the catalogue service. The History tab has nothing behind it |
| Editors of the six kinds | Assets read and written as drafts; the JSON Schema of each kind | The meta-model, its schema and its loader exist. Drafts and an authoring service do not |
| Validation in the browser | The validator as WebAssembly | Not built; the rules exist as a library |
| Validation of tier 2; effective definition; differences | The catalogue's check | Exist as a library; for a release the catalogue service offers them (`GetObject`); not offered for a draft |
| Generated model | The projection of a catalogue to a Cube model and a binding file | Exists as a library and in every release; the catalogue service offers a release's (`GetGeneratedModel`); not offered for a draft |
| Lineage and impact | The references of a release's semantic model, and what rests on an object | Exists: `GetLineage` of the catalogue service. The groups granted a metric and the checks to run again are not in a release |
| Data checks from the product | The checks run on request for a draft, their report kept | Exist as a command on asset files; the report a release kept is readable with its objects (`GetObject`); not offered as a service |
| The assistant | The authoring tools as an interface the assistant and agents call; a model the deployer configures, on the authoring side only; proposals with evidence | Not built. The validator, the dry run and reconciliation that the tools wrap exist |
| Who wrote | The author of each field of a draft; confirmation | Not built |
| Change units, review | Change units with states, comments and a record, in a database; export and import as asset files | Not built |
| Admission, release | A release from approved change units; the check report required | The release and its gate exist as a command, on asset files. Admission as a list does not |
| In effect, roll back | A version in effect for a line; switching | Not built |
| Access | Users and groups from the provider; grants; requests; service accounts; audit | Not built |
| Operations | Counters and logs of the services | Counters exist; executions, assistant runs and findings are not kept |

## 13 Delivered in steps

Each step serves those who ask and those who define together, as the owner decided, and each is usable by itself.

| Step | Those who ask get | Those who define get | Behind it |
| --- | --- | --- | --- |
| F1 Read and trust | Sign-in; the list of metrics; metric page with implementations compared; Explore with plan, result and basis | The catalog, read-only: every object of the release with its tabs; the generated model; lineage | A browser gateway and sessions; identity in requests; assets and projection of a release as a service |
| F2 Scoped and proposed | Grants and row scope enforced; my scope; View as; asking for access | The editor of the six kinds, with tiers 1 and 2 as problems while editing; change units; review | Grants, requests and audit; scope as filters; an authoring service with drafts; the validator as WebAssembly |
| F3 Checked and released | The version in effect; history of a metric | Data sources and profiles; data checks run and shown; impact; admission; release, in effect, roll back | Metadata and profiles; checks and release as services; a version in effect |
| F4 With the assistant, and recorded | Basis of any past number; query history | The assistant beside every authoring page; who wrote what; a whole change drafted; descriptions and repairs in place; findings | The authoring tools; provenance in drafts; execution records |
| F5 Run | — | — | Operations pages; service accounts; periodic review |

The building can be spread. These parts depend on each other only where the table says, and each is a change of its own:

| Part | Needs first | Unblocks |
| --- | --- | --- |
| Front-end shell: sidebar, top bar, routing, sign-in, the read-only pages | Gateway and session | Every page |
| Gateway and session: the services from a browser (semantic layer 7.5): built | — | The shell |
| Identity in requests; grants; scope as security filters; scope in the basis | Gateway | Scoped Metrics, Access |
| Assets and projection of a release, as a read service (semantic layer 7.4): built | — | The catalog, generated model, lineage in F1 |
| Authoring service: drafts, change units, states, comments | Identity | Editors, Changes, review |
| Validator as WebAssembly | — | Tier 1 in the browser |
| Metadata and profile reader | Connections | Data sources, the helpers of the dataset editor |
| Data checks as a service, on drafts | Authoring service | Checks tab, admission |
| Release as a service; admission; version in effect | Authoring service | Releases |
| Execution records | Identity | Query history, basis later, Operations |
| Authoring tools for the assistant and agents; provenance; the assistant's panel | Authoring service | Chapter 7 |

**Choices of implementation**, decided with the questions of chapter 15:

| Choice | Is |
| --- | --- |
| Language | The product speaks Chinese first. Its words are kept apart from its code from the first day, and English is second. What people write in assets is in the language they wrote it in |
| Front end | React and TypeScript, built with Vite, with Ant Design for tables, forms and trees, a graph library for lineage and a code editor for text; restyled to the plain look of the prototype |
| Where it lives | In this repository, under `web/`, beside the design, the prototype and the contracts it follows |
| How it calls | Through the gateway of semantic layer 7.5, in JSON. The metric service keeps its gRPC interface |

## 14 The prototype

`docs/design/prototype/index.html`, opened in a browser, with no server and made-up data. It is for deciding how pages read and flow, not a start of the front end's code.

- It has every page of chapters 3 to 11, in the frame of 3.1 and in the plain look of principle 12.
- A switch at the top signs in as one of seven people, or as an agent outside the product, so that roles, grants and row scope can be seen to change what each sees.
- Numbers are computed in the page from a few made-up rows, so a scope, a grant or a version put into effect visibly changes them. Problems, effective definitions, differences and generated cubes and views are computed from what is in the editors.
- There is no model behind it: what the assistant says is written beforehand or put together from the assets, and the panel says so.
- In it the text of an asset can be edited where a key holds one line; lists and nested keys are edited in the form.
- What it shows that is not built is almost everything; chapter 12 says what stands behind each page today.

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

Decided by the owner on 2026-12-07, after reviewing 0.2:

| # | Decision |
| --- | --- |
| 7 | The product's features and prototype are planned with Databricks' product as the reference, from its public documentation |
| 8 | The pages are plain: AI is a capability inside the work, and nothing looks made for show |
| 9 | Conversation and the assistant are for the authoring side only. A number is asked by a structured query, never in words; serving calls no generative model |

Decided by the owner on 2026-12-07, on the nine questions that were open:

| # | Decision |
| --- | --- |
| 10 | Drafts and change units are kept in a database; the repository is the authority for what is released. A change unit can be exported and imported as asset files, and who approved is written into the record of a release |
| 11 | A grant is one domain owner's act. A second is needed for a grant to oneself or one's own group, for a service account's right to act for groups, and where a business line asks for it. Revoking is always one person's |
| 12 | A scope is not stated by time |
| 13 | A metric that is not granted is listed with its name and definition for members of the business line, unless it is marked restricted |
| 14 | What the assistant was sure of can be confirmed together; what it was less sure of, or left a question on, is confirmed field by field |
| 15 | Chinese first, with the product's words kept apart from its code; English second |
| 16 | React, TypeScript, Vite and Ant Design, in this repository under `web/`, calling through a gateway in JSON |
| 17 | The text of an asset can be edited and the form follows, in two steps: first read-only with import, then edited in place |
| 18 | The model behind the assistant is replaceable and configured by the deployer. The assistant is a service of its own on the authoring side; no row of data goes to the model; each draft records the model and its version |

Decided by the owner on 2026-12-09:

| # | Decision |
| --- | --- |
| 19 | The front end talks to one process, the browser gateway: a fourth binary of the same image, which fronts the metric service and the catalogue service and not the compile service (semantic layer 7.5) |
| 20 | A session is a short-lived cookie encrypted with the gateway's key; nothing is kept on the server, so replicas share no store |
| 21 | The gateway holds the read tokens of the two services in the first build; identity in requests is designed with roles and grants |
| 22 | The gateway serves the built front end from the same origin as the API |

Open: nothing at this version. What building raises is added here.
