# Glossary

| Term | Meaning here |
| --- | --- |
| Contract | The input and output formats the kernel accepts and returns: Cube's data model format, Cube's query format, and the compile result. Narrowed to a baseline, not extended. |
| Baseline | The set of Cube features the kernel supports. It has two levels. It describes the kernel only. |
| B0 | Baseline level 0: single-cube aggregation, filtered measures, ratios, many-to-one joins, filters and time ranges. The SQL is one flat `SELECT`. |
| B1 | Baseline level 1: multi-fact queries, time shifts, period-to-date, views, detail queries. The SQL uses common table expressions. |
| Kernel | The compile kernel: the crates `pp-cube-compile`, `pp-cube-adapter`, `pp-cube-dialect` and `pp-cube-model`. A pure function from model, query and context to SQL and parameters. No IO, no credentials, no session state. |
| Semantic layer | What the project is becoming: defining, releasing and serving metrics, with the kernel as one step inside. Designed in `docs/design/semantic-layer.md`; above the kernel, nothing of it exists yet. |
| Phase | One step of the order of work in the design, P1 to P5. For the layer above the kernel it is what a baseline level is for the kernel. |
| Asset | One authoritative definition of the semantic layer, one file: a dimension, a logical dataset, an analysis view, a business metric or a technical metric. |
| Analysis view | The asset that says which measures and fields of which datasets are offered together. Projected to a Cube view. |
| Business metric | A dictionary entry: what the business means by a metric, in words. Nothing in it is parsed. |
| Technical metric | An implementation of one business metric, configured on the measures of a view: an expression, filters, shifts in time. |
| Projection | Generating the kernel's Cube model from released assets. Its result must be a valid Cube model. Also: sending released content to the context service, one way. |
| Snapshot | What a release produces, immutable: the definitions, the projected Cube model, the binding file and a digest. |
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
