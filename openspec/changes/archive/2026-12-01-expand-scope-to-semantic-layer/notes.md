# Notes

## Done

- The public design now describes the project as it is to be: `semantic-layer.md` (new), `engine-design.md` and `engine-kernel.md` (0.5).
- README, guide and the OpenSpec context point at it and say what exists today.

## Verified

- Figures in the design against the manifests, by `the_design_states_the_figures_the_manifests_give`.
- Template counts in kernel design 6.3 against the `source:` lines of `templates/*.yaml`: Presto 36 base and 19 PrestoDB; Doris 34, 7 MySQL and 9 own; Druid 40, 7 Druid, 1 MySQL and 5 own.
- The two aliases named in 6.10 against `crates/pp-cube-adapter/src/rolling.rs` and `templates/druid.yaml`.
- No upstream file copied: no adapted-from notice anywhere under `crates/`.

## Not verified

- Whether Cube's Databricks dialect could seed a Spark dialect. The design says it has not been looked into.
- Whether the planner's pre-aggregation matching is usable without the Node layer. The design says not used and not verified.

## Learned

- The first revision of the wider design placed search and context for agents inside this project, following an older product document. The owner's later decision record made the context service a separate system; the design was corrected before it reached this repository.

## Open

- Where drafts and change units live.
- The cost of an upstream upgrade.
- Who owns each of the two contracts.
- How today's service interface merges with the new ones.
- `AGENTS.md` opening line: a harness change.
