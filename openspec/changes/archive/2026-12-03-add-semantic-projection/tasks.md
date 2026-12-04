# Tasks

## 1. Meta-model

- [x] 1.1 The `expr` of a measure names a field; verified by P1-META-009.
- [x] 1.2 The catalogue gives its datasets, views and metrics in order; four enums serialize; verified by the projection's tests.

## 2. Projection

- [x] 2.1 Datasets to cubes, views to views (`project.rs`); verified by P1-PROJ-001.
- [x] 2.2 Technical metrics to measures: copy, window, shift, ratio, derived; verified by P1-PROJ-002 and P1-PROJ-006.
- [x] 2.3 Conditions and literals (`condition.rs`); verified by P1-PROJ-003, P1-PROJ-005 and P1-PROJ-008.
- [x] 2.4 Mandatory filters as the cube's `sql`; verified by P1-PROJ-004.
- [x] 2.5 The binding file (`bindings.rs`); verified by P1-PROJ-007.
- [x] 2.6 Refusals; verified by P1-PROJ-009.
- [x] 2.7 Determinism; verified by P1-PROJ-010.

## 3. Documents

- [x] 3.1 `crates/pp-semantic-projection/README.md`, `README.md`, `docs/design/semantic-layer.md` 0.6; verified by the check script.
- [x] 3.2 Read every golden file before it was kept: the model, the SQL of each metric, the binding file.

## Workflow follow-up

- Archived in the same pull request.
- The glossary says that nothing above the kernel exists yet; it is a harness path and travels alone.
- Next: executed cases for a projected model on the three engines; or the asset repository, so that a projection is written where the service reads models.
