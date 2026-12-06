# Product design

| Item | Value |
| --- | --- |
| Version | 0.1, public edition |
| Date | 2026-12-06 |
| Status | A design for iteration. Nothing of the front end is built. What the pages need behind them, and whether it exists, is in chapter 9. A clickable prototype with made-up data accompanies it (chapter 11) |
| Scope | The product people use: finding and asking metrics, defining and releasing them, and deciding who may see what |
| Companion documents | [Semantic layer design](semantic-layer.md), which this product is the face of |

Until now the project was libraries, two services and command lines. This document designs the product on top of them. Three things were decided by the owner on 2026-12-06 and shape it: a person signs in through an identity provider outside the product, and what they may see is granted inside it; the design is delivered as this document and a prototype to iterate on; and the first version serves those who ask metrics and those who define them together, each with a closed loop.

## 0 Conclusions first

1. **One product, four workspaces.** Metrics (find and ask), Studio (define), Releases (review and release), Access (who may see what). Operations is a fifth, for those who run it.
2. **A business person never writes a file.** Every asset is edited in a form; the text of the asset is one click away and is what is reviewed and released.
3. **Nothing is in effect without a change unit.** An edit, a grant and a release are each a proposal that somebody else approves, with a record.
4. **Every number shows what it rests on,** and every refusal says what to change. The product never shows a number it cannot explain.
5. **Access is by business metric and by rows.** A grant names metrics and a scope by dimension values. A scope is enforced where the number is computed; a metric that cannot be held to a scope is refused, not answered.
6. **The product adds no logic.** Which implementation answers, what a refusal means, what is valid: decided by the layer below, shown here.

## 1 Who uses it, and for what

### 1.1 Roles

| Role | Is | Comes to |
| --- | --- | --- |
| Analyst | Reads and asks metrics; most users | Find a metric, understand it, get a number and trust it |
| Business owner | Owns what a metric means | Write and maintain dictionary entries; approve definitions |
| Data engineer | Knows the tables | Define datasets, views and technical metrics; run data checks |
| Release approver | Decides what goes into effect | Review a change unit; release; roll back |
| Domain owner | Owns a business line's data | Grant access: which metrics, which rows |
| Operator | Runs the services | See health, refusals, failures and releases |
| Service account | A BI tool or a back end | Ask metrics for its own users, through the metric service |

One person may hold several roles. A role is held for a business line.

### 1.2 What each must be able to do without help

| Role | The path that has to work end to end |
| --- | --- |
| Analyst | Search → metric page → choose dimensions and a period → number → its basis |
| Business owner | New business metric in a form → submit → see it reviewed and released |
| Data engineer | New technical metric on a view → validate → run data checks → submit |
| Release approver | Open a change unit → difference, impact, checks → approve → release |
| Domain owner | Grant a group a metric with a scope → see exactly what that group sees |

## 2 Principles of the product

| # | Principle | In the product |
| --- | --- | --- |
| 1 | A definition is text, edited as a form | Form and text are two views of one asset; neither can say what the other cannot |
| 2 | Wrong is told at once, where it is | First-tier validation runs in the browser while typing; a finding points at its field |
| 3 | A refusal is help | Each refusal code has its own words and a next step; none is a red box with a stack trace |
| 4 | Proposals, not edits | Whatever changes what others see goes through a change unit and a second person |
| 5 | What I see is what I may see | A page shows only what the viewer is granted; what is hidden is not hinted at |
| 6 | Explain the number | Implementation, definition, release, scope applied, statement: always one click from a number |
| 7 | The same words everywhere | Business metric, technical metric, implementation, release, scope: one meaning each, as in the glossary |

## 3 Structure

### 3.1 Map of the product

```text
Metrics                Studio                 Releases             Access              Operations
├─ Catalogue           ├─ Change units        ├─ In review         ├─ People, groups   ├─ Services
├─ Metric page         ├─ Assets by kind      ├─ Versions          ├─ Grants           ├─ Executions
│  ├─ Definition       │  ├─ Dimension        │  ├─ In effect      │  ├─ Metrics       ├─ Refusals, failures
│  ├─ Implementations  │  ├─ Dataset          │  └─ Roll back      │  └─ Row scope     └─ Data checks
│  ├─ Dimensions       │  ├─ Analysis view    └─ Release record    ├─ View as
│  └─ History          │  ├─ Business metric                        └─ Audit
├─ Explore             │  ├─ Technical metric
└─ Basis of a number   │  └─ Baseline
                       └─ Data checks
```

A workspace is shown to a person only if one of their roles uses it.

### 3.2 What is on every page

| Element | Shows | Why |
| --- | --- | --- |
| Business line | The line worked in; a switch between those the person has a role in | Assets, releases and grants are by business line |
| Version | The release in effect, or the draft of a change unit being worked on | A page never mixes two versions |
| Who | The signed-in person, their roles in this line, and their scope in words | Nobody wonders why they see fewer rows |
| Viewing as | A banner when a domain owner looks through another's eyes | It can never be mistaken for one's own view |
| Search | Metrics and assets by name, synonym and id, within what the person may see | The first thing most people do |

## 4 Asking metrics

### 4.1 Catalogue

Business metrics of the release in effect, as cards or rows: name, definition in a sentence, unit, owner, how many implementations, the dimensions it can be asked by. Filters: owner, dimension, freshness available. A metric the person is not granted is not listed.

### 4.2 Metric page

| Tab | Shows |
| --- | --- |
| Definition | The dictionary entry: name, definition, formula in words, unit and precision, owner, synonyms, version |
| Implementations | The technical metrics side by side: role, priority, freshness, exactness, coverage; **what each computes** as the effective definition; and for an alternative, **its differences from the primary** as computed, beside the deviation its author states |
| Dimensions | The dimensions it can be asked by, and by which implementation; the person's own scope on each |
| Baseline | The values it is reconciled with, their source, and the last check |
| History | Versions of the entry and of its implementations, each with its change unit and release |

The Implementations tab is where "why are there two numbers" is answered before it is asked.

### 4.3 Explore

A person composes a query without knowing its form: the metric is given; dimensions are chosen from those available; a period with a granularity; filters by dimension values; optionally what is needed of freshness and exactness.

- Choices that cannot be answered are not offered: a dimension no implementation supports is absent; a metric counted over time asks for a period before anything else.
- Before running, the page says **which implementation would answer and why**, from the plan. Changing a need (fresher data) shows the choice change.
- The result is a table and a chart, with the unit and precision of the business metric. The query as JSON, and as a call of the Java client, can be copied.
- A refusal is shown in the place it is about, in words: "No implementation covers before 2025-01-01. The earliest period you can ask is …".
- The person's scope is stated above the result: "Shown for line of business: Motor, Property".

### 4.4 Basis of a number

A panel for any result: the release and its digests; the business metric and its version; the implementation with what it computes; every implementation considered and why each was or was not taken; the scope that was applied; the query; the statement by fingerprint; when it ran and who asked. It can be linked to and exported.

## 5 Defining metrics

### 5.1 The change unit

The only way to change what is defined. It holds every asset one modification touches.

```text
Draft ──validate──▶ Validated ──submit──▶ In review ──approve──▶ Approved ──release──▶ Released
  ▲                     │                     │
  └──────edit───────────┴──request changes────┘        Withdrawn, Rejected: ends
```

- A draft is visible to its author and those they share it with. It is never visible in Metrics.
- Submitting needs tiers 1 and 2 to pass. Releasing needs a second person, and tier 3 where the line requires it.
- The page of a change unit has: the assets touched, the difference, the impact, validation, data checks, the conversation, and the record of who did what.

### 5.2 An editor for each kind

| Kind | The form asks | Helped by |
| --- | --- | --- |
| Business metric | Name, definition, formula in words, unit, precision, owner, synonyms | Entries that look alike, shown while typing the name |
| Technical metric | Which business metric and version; the view; simple, ratio, derived or cumulative; inputs from the view's measures; filters; shifts and windows; profile; coverage; priority; baseline | Only measures and fields the view offers can be chosen; the effective definition is shown as it is built |
| Dimension | Type; values listed or governed elsewhere; attributes; parent | Values found in the data |
| Dataset | Table; grain; fields and the dimension each stands for; measures; joins with cardinality; mandatory filters; limits | Columns and keys read from the engine |
| Analysis view | Root dataset; paths; the measures and fields taken along each | A picture of the joins; a dimension reached by two paths is flagged as it happens |
| Baseline | The business metric; rows of period, slice and value; where they were copied from | Paste from a spreadsheet |

Every editor has a **Text** tab with the asset as it will be stored. Editing either updates the other. A business person need never open it; a reviewer usually does.

### 5.3 Validation where the work is

| Tier | Runs | Shown |
| --- | --- | --- |
| 1, one document | In the browser, while typing: the validator of the layer compiled to WebAssembly, the same rules as the server | Under the field, at once |
| 2, between assets | On the server, on save and on demand | In a panel, each finding linked to its asset and field |
| 3, on the data | On an engine, on demand: dry runs, grain, join keys, baseline, primary | As a report: passed, failed with what was found, not run with why. Not run is never shown as passed |

### 5.4 Several implementations

A second implementation of a business metric opens with the question "why another?", answered by a difference in its profile. The editor then shows the computed differences from the primary one. A difference of logic cannot be submitted until the author has stated the deviation in words; a difference of place is left to the data check against the primary.

### 5.5 Difference and impact

- **Difference**: the assets as text, side by side, and above it in words what changed ("the filter on payment kind was removed").
- **Impact**: the technical metrics, views and business metrics that depend on what changed; the baselines that now need a check; and who is granted what is affected.

### 5.6 Drafting with an agent

A button in an editor asks the authoring agent for a draft from a description, a document or a table. What comes back is a draft in a change unit like any other, with a source beside each field and the agent's open questions for the reviewer. An agent cannot submit for release and cannot approve; those buttons are not there for it.

## 6 Reviewing and releasing

### 6.1 Review

A reviewer's queue by business line. Opening a change unit shows, in this order: what it is for; the difference in words and as text; the impact; validation of tiers 1 and 2; the data checks with their date and the assets they are of; open questions. Approve, request changes, or reject, each with a comment. The author cannot approve their own.

### 6.2 Release

- A release takes the approved change units of a line and makes a version. The page lists what it will contain and whether each part has passed its checks.
- Where the line requires data checks, the release button is unavailable until a report of exactly these assets shows every check passed; the page says which check is missing.
- A release does not change what is in effect. **Putting a version into effect** is its own step, with its own confirmation, and so is **rolling back**: choosing an earlier version to be in effect. Nothing is deleted.
- The record of a release shows each asset by version and digest, the report of its checks, who approved and who released.

## 7 Identity and access

### 7.1 Signing in

A person signs in through the organisation's identity provider (OpenID Connect). The product holds no secret of a person. Users and groups come from the provider; the product keeps what it grants them.

### 7.2 Roles

| May | Analyst | Business owner | Data engineer | Release approver | Domain owner | Operator |
| --- | --- | --- | --- | --- | --- | --- |
| Read granted metrics and ask them | yes | yes | yes | yes | yes | — |
| Draft and validate | — | yes | yes | yes | — | — |
| Run data checks | — | — | yes | yes | — | — |
| Approve a change unit | — | own domain | — | yes | — | — |
| Release, put into effect, roll back | — | — | — | yes | — | — |
| Grant and revoke | — | — | — | — | yes | — |
| View as another | — | — | — | — | yes | — |
| See services, executions, failures | — | — | — | — | — | yes |

Permission to define a metric is not permission to see its data: a data engineer's trial computations run under their own grants.

### 7.3 Grants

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
- An explicit denial wins over any grant. A grant ends on its date.
- A grant is proposed and takes effect when recorded; revoking is immediate. Both are in the audit with who and why.

### 7.4 How a scope reaches a number

| Step | What happens |
| --- | --- |
| The request | The metric service learns who asks from the signed-in session, or from a service account acting for a named person |
| The grant | The person's grants for the metric give the scope, as conditions on dimensions |
| The plan | An implementation is a candidate only if its view has a field for every dimension of the scope. One that cannot be held to the scope is not used |
| The filter | The scope becomes filters beside the query's own, which the query cannot widen |
| The answer | Its basis records who asked and the scope that was applied |
| No candidate | The query is refused, and says the metric cannot be shown within the person's scope |

A person is told their scope. They are not told what lies outside it.

### 7.5 Seeing what another sees

A domain owner can open Metrics as a named person or group. Everything is computed under that subject's grants, a banner says so on every page, and each such view is in the audit. This is how a grant is checked before it is given, and how "I cannot see it" is answered.

### 7.6 Service accounts

A BI tool or a back end holds a credential of its own and asks **for** a person it names. The product grants the account the right to act for people of given groups. A number asked this way is scoped as that person, and its basis names both.

## 8 Operations

- **Services**: replicas, version, releases open, computations running against their limit.
- **Executions**: by time, metric and outcome, each with its basis.
- **Refusals and failures**: counted by code and by step; the commonest refusals are the product's to-do list ("asked without a period").
- **Data checks**: the last report of each business line, what failed and what did not run.

## 9 What the pages need behind them

| Page | Needs | State |
| --- | --- | --- |
| Catalogue, metric page | The metrics of a release with their implementations, definitions and differences | Exists: `ListMetrics`, `GetMetric` |
| Explore | The plan of a query; a computation with its basis | Exists: `Check`, `Compute` |
| Explore | The dimensions a query can still use; the values of a dimension | Not built |
| Basis of a number, afterwards | Executions kept, with a number to ask by | Not built |
| Any page in a browser | The services reachable from a browser; a session | Not built: the services speak gRPC with a shared token |
| Who, scope, View as | The caller's identity in every request; grants; scope as filters; the scope in the basis | Not built. The kernel takes security filters and the query cannot widen them; nothing above it passes any |
| Editors | Assets read and written as drafts; the JSON Schema of each kind | The schema exists. Drafts and an authoring service do not |
| Validation in the browser | The validator as WebAssembly | Not built; the rules exist as a library |
| Validation of tier 2, impact | The catalogue's check; the effective definition and differences | Exist as a library; not offered as a service |
| Data checks from the product | The checks run on request, their report kept | Exist as a command; not offered as a service |
| Change units, review | Change units with states, comments and a record | Not built |
| Release | A release from approved change units; the check report required | The release and its gate exist as a command, on asset files |
| In effect, roll back | A version in effect for a line; switching | Not built |
| Access | Users and groups from the provider; grants; audit | Not built |
| Operations | Counters and logs of the services | Counters exist; executions are not kept |

## 10 Delivered in steps

Each step serves both those who ask and those who define, as the owner decided, and each is usable by itself.

| Step | Those who ask get | Those who define get | Behind it |
| --- | --- | --- | --- |
| F1 Read and trust | Sign-in; catalogue; metric page with implementations compared; Explore with plan, result and basis | The assets of the release, by kind, as form and text; validation of tier 1 in a playground | A browser gateway and sessions; identity in requests; the validator as WebAssembly |
| F2 Scoped and proposed | Grants and row scope enforced; "my scope"; View as | Business and technical metrics edited in forms; change units; review | Grants and audit; scope as filters; an authoring service with drafts |
| F3 Released from the product | The version in effect; history of a metric | All six kinds edited; data checks run and shown; difference and impact; release, in effect, roll back | The checks and the release as services; a version in effect |
| F4 Recorded and assisted | Basis of any past number; available dimensions and values | Drafting with an agent; evidence beside fields | Execution records; the authoring tools |
| F5 Run | — | — | Operations pages; periodic review; usage |

F1 needs the least that does not exist and shows the most of what does.

## 11 The prototype

`docs/design/prototype/index.html`, opened in a browser, with no server and made-up data. It is for deciding how pages read and flow, not a start of the front end's code.

- It has every workspace of 3.1, with the pages of chapters 4 to 8 at the depth needed to judge them.
- A switch at the top signs in as one of several people, so that roles, grants and row scope can be seen to change what each sees, and View as can be tried.
- Its data is the example's claims metrics. Numbers are computed in the page from a few made-up rows, so a scope visibly changes them.
- What it shows that is not built is everything; chapter 9 says what stands behind each page today.

## 12 Decisions and open questions

Decided by the owner on 2026-12-06:

| # | Decision |
| --- | --- |
| 1 | A person is authenticated by an identity provider outside the product. Roles, the metrics a person may ask and their row-level scope are granted inside the product |
| 2 | The product design is this document and a clickable prototype, iterated together |
| 3 | The first version serves those who ask metrics and those who define them at once |

Open:

| # | Question |
| --- | --- |
| 1 | Where drafts and change units are kept: as files beside the assets in the repository, or in a database with the repository as the authority for what is released |
| 2 | Whether a grant needs a second person, as a change to a definition does |
| 3 | Whether a scope may also be stated on a time dimension ("the last two years only") |
| 4 | Whether a denied metric is hidden or listed as "ask for access", and who is asked |
| 5 | Which languages the product speaks first |
| 6 | The front end's own technology; nothing in this design depends on it |
