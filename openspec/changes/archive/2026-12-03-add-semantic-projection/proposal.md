# Proposal

## Why
Assets can be written and checked, and nothing can be computed from them. The kernel compiles a Cube model; the design says released assets are projected to one. With projection, a definition reaches SQL for the first time, and the questions the design left open about what the kernel accepts get answers held as golden files.

## What Changes
- A new crate, `crates/pp-semantic-projection`: `project(catalogue)` gives a Cube model and the binding file, or says what could not be projected.
  - A dataset becomes a cube that is not public; its mandatory filters become the cube's `sql`.
  - A view becomes a view.
  - A technical metric on one view becomes one measure the view takes in: a copy of an aggregate for `simple` and `cumulative`, a `number` for `ratio` and `derived`, with helper measures for an input that is filtered or shifted in time.
  - The binding file lists, for each business metric, its implementations and where each is found.
- In the meta-model: the `expr` of a measure names a field of its dataset, so that SQL is written in fields only; the `expr` of a field is written over `{CUBE}.column`. The catalogue gives its assets in order.
- Golden files: the projected model of the examples, the Presto SQL of each example metric, the binding file.
- `docs/design/semantic-layer.md` 0.6: the projection as built, what the kernel answered, what is refused.

## Non-goals
- A technical metric on several views; a filter pushed down into a calculated input; filter operators beyond eight; conditions on time fields.
- Executing the SQL. The tests compile for three engines and the SQL was read; no engine ran it.
- Writing the projection to the model store, snapshots, a command line.

## Capabilities
### New Capabilities
- `semantic-projection`: assets to the Cube model and the binding file.
### Modified Capabilities
- `semantic-meta-model`: the expression of a measure names a field.

## Impact
New: `crates/pp-semantic-projection`. Changed: `crates/pp-semantic-model` (one rule, iterators, serialization of four enums, one example), `docs/design/semantic-layer.md`, `README.md`, `Cargo.lock` (one more workspace member; no new third-party package). Phase P1; the kernel is not touched and no existing golden changes.
