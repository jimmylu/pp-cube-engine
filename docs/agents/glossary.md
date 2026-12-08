# Glossary

| Term | Meaning here |
| --- | --- |
| Contract | The input and output formats the kernel accepts and returns: Cube's data model format, Cube's query format, and the compile result. Narrowed to a baseline, not extended. |
| Baseline | The set of Cube features the kernel supports. It has two levels. It describes the kernel only. Not the asset of that name: see Baseline asset. |
| B0 | Baseline level 0: single-cube aggregation, filtered measures, ratios, many-to-one joins, filters and time ranges. The SQL is one flat `SELECT`. |
| B1 | Baseline level 1: multi-fact queries, time shifts, period-to-date, views, detail queries. The SQL uses common table expressions. |
| Kernel | The compile kernel: the crates `pp-cube-compile`, `pp-cube-adapter`, `pp-cube-dialect` and `pp-cube-model`. A pure function from model, query and context to SQL and parameters. No IO, no credentials, no session state. |
| Semantic layer | What the project is becoming: defining, releasing and serving metrics, with the kernel as one step inside. Designed in `docs/design/semantic-layer.md`. Ten crates of it exist: `pp-semantic-model`, `pp-semantic-projection`, `pp-semantic-release`, `pp-semantic-execute`, `pp-semantic-check`, `pp-semantic-metric`, `pp-semantic-compute`, `pp-semantic-service`, `pp-semantic-catalogue` and `pp-semantic-catalogue-service`. Nothing yet approves a release, and neither the metric service nor the catalogue service knows who asks. |
| Phase | One step of the order of work in the design, P1 to P5. For the layer above the kernel it is what a baseline level is for the kernel, and the level of its scenario ids: `P1-PROJ-002`. |
| Asset | One authoritative definition of the semantic layer, one file: a dimension, a logical dataset, an analysis view, a business metric, a baseline or a technical metric. |
| Analysis view | The asset that says which measures and fields of which datasets are offered together. Projected to a Cube view. |
| Business metric | A dictionary entry: what the business means by a metric, in words. Nothing in it is parsed. |
| Technical metric | An implementation of one business metric, configured on the measures of a view: an expression, filters, shifts in time. |
| Baseline asset | Expected values of one business metric, each for a period and a slice by dimensions, copied from a source people trust. An asset file that defines nothing and is not projected. A technical metric names one with a tolerance, and a data check compares the two. |
| Catalogue | Loaded assets taken together, one for each kind and id (`pp-semantic-model`). Its check is the second tier of validation. Not `pp-semantic-catalogue`, which reads the assets of a released version as files: see Catalogue service. |
| Tier | A level of validation of assets. 1: what one document shows by itself. 2: what holds between assets, in a catalogue. 3: what needs an engine: the data checks. |
| Data check | One question of the third tier, asked of an engine as a Cube query the kernel compiled (`pp-semantic-check`, the tool `ppcube-check`): a dry run, the grain of a dataset, the key of a join, a metric against its baseline, an alternative implementation against the primary. Built for Presto and Druid. |
| Check report | What a run of the data checks wrote: the digest of the asset files it checked, and each check as passed, failed or not run. Not run is never passed. A release keeps the report if it is of the same files, and with `--require-checks` is made only when every check ran and passed. |
| Execution | Running one statement the kernel compiled on an engine and returning its rows (`pp-semantic-execute`): Presto and Druid over HTTP. Doris is paused by the owner: Doris 2.1.8 answers a prepare with a packet the maintained Rust clients do not read; the findings are on the branch `change/add-doris-execution`. The kernel itself still executes nothing. |
| Projection | Generating the kernel's Cube model from the assets of a catalogue (`pp-semantic-projection`). Its result must be a valid Cube model, and Cube Core is given one in the engine checks. Also, as designed: sending released content to the context service, one way. |
| Binding file | Beside a projected model: for each business metric, its technical metrics and the members that stand for them. The metric service is to read it; the kernel does not. |
| Metric query | A query by business metric: the id of a business metric, dimensions by id, a period with a granularity, filters, and what is needed of freshness and exactness. It names no view, measure or field. The contract of `pp-semantic-metric`. |
| Plan | How a metric query is answered, from the binding file of a release alone: the implementation that fits first by priority, every implementation with why it was or was not taken, and the Cube query on its view. A query that cannot be answered is refused with a code and reasons. |
| Basis | What an answer rests on, returned with it (`pp-semantic-compute`, the tool `ppcube-metric`): the release and its digests, the metric and its version, the implementation and why it was chosen, the query, and the statement by fingerprint. Not yet kept anywhere. |
| Metric service | `pp-semantic-service`, the binary `ppcube-metric-service`: metric queries over gRPC (`ppcube.metric.v1`), a process of its own that embeds the kernel. Not the compile service (`pp-cube-service`), which compiles Cube queries, executes nothing and holds no credential of an engine. A request names the business line and the version. |
| Catalogue service | `pp-semantic-catalogue-service`, the binary `ppcube-catalogue-service`: the assets of a release over gRPC (`ppcube.catalogue.v1`), read-only, a process of its own that reaches no engine and writes nothing; its logic is the library `pp-semantic-catalogue`. A request names the business line and the version. |
| Refusal, failure | The two results of a metric query that is not answered. A refusal: the caller can correct the query; a code from a closed set and the reasons. A failure: the query is fine and a step failed; its kind is the step. Neither is a transport error. |
| Release | Writing the assets of one business line, checked and projected, as a version in the repository (`pp-semantic-release`, the tool `ppcube-release`): `releases/<version>/` with a record, the binding file and the definitions, and `models/<version>/`, which the compile service loads. Written once; it can require the check report; no approval stands in front of it yet. |
| Snapshot | What a release produces, immutable: the definitions, the projected Cube model, the binding file and digests. Switching replicas to one as a whole, and rolling back, are designed and not built. |
| Upstream | Cube's repository at the pinned commit, in `vendor/cube`. |
| Planner | Upstream's `cubesqlplanner` crate: semantic planning and SQL generation. Not thread-safe. |
| Adapter | `pp-cube-adapter`: implements the bridge interfaces the planner requires. The only crate that touches the planner's interfaces. |
| Dialect | The templates and functions that make the planner emit SQL for one engine. Data files in `templates/`, code in `pp-cube-dialect`. |
| Facade | `pp-cube-compile`: the one entry point, `compile(model, query, context)`. |
| Capability | One area of specified behaviour, with its own spec under `openspec/specs/`. |
| Scenario | One testable WHEN/THEN case in a spec, with a stable id such as `B0-AGG-003`. |
| Golden | A stored expected SQL output, kept as a snapshot and compared on every test run. |
| Conformance | Comparing the kernel's output with Cube Core's for the same model and query. |
| Change | One unit of work: proposal, spec delta, design, tasks, then implementation. |
| Harness | Everything that controls how work is done and checked: CI, `scripts/`, agent instructions, lint and toolchain configuration. |
| Gate | A point where the owner's approval is required; mechanically, the `owner-approval` check. |
