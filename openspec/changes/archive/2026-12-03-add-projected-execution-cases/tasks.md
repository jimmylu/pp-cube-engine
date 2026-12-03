# Tasks

## 1. Projection

- [x] 1.1 `to_yaml`: the model as text without empty keys; verified by P1-PROJ-011.

## 2. Cases

- [x] 2.1 Assets over the insurance fixture (`fixtures/assets`), loaded and projected in `semantic.rs`; verified by P1-EXEC-001.
- [x] 2.2 The projection as part of the shared model; verified by P1-EXEC-001 and by the existing goldens, which gain entries and lose none.
- [x] 2.3 Nine cases with rows computed by hand; verified by the Presto, Doris and Druid tiers.
- [x] 2.4 Three relations to Cube Core on Druid stated; verified by B0-EXEC-007 and the Druid tier.
- [x] 2.5 The figures in the README, the guide and the design; verified by `the_design_states_the_figures_the_manifests_give`.

## 3. Documents

- [x] 3.1 `docs/design/semantic-layer.md` 0.7 and the projection's README say what is now shown; verified by the check script.

## Workflow follow-up

- Archived in the same pull request.
- Next, in a change of its own: the design documents against the code as it is, with their Chinese translations.
