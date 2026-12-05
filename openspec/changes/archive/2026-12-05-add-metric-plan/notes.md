# Notes

## Done

- `pp-semantic-metric`: the query by business metric and its plan. The binding file lists dimensions and is read back.

## Verified

- `cargo test -p pp-semantic-metric`: P2-PLAN-001 to 005 on a release built from the example assets, the binding file read from the release's own file.
- Every planned Cube query compiles on the model of that release for Presto, Doris and Druid, with as many columns as the plan says.
- The binding file's golden gained the dimensions; the release record's golden changed in one digest.

## Not verified

- A plan executed on an engine. That is the next change.

## Learned

- Serde reads a struct from a JSON list of its values in order. The contract refuses that explicitly.
- The binding file was enough to plan with, but for the types of dimensions.

## Open

- What a second time dimension in a query means beside the metric's own time.
- Whether a query without a period should be allowed at all on large facts; a dataset's limits say whether a period is required, and the plan does not read them yet.
