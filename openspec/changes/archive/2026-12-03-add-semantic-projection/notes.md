# Notes

## Done

- `project(catalogue)`: a Cube model and the binding file, or findings.
- Ten example technical metrics compile for Presto, Doris and Druid.

## Verified

- `cargo test -p pp-semantic-projection`: 10 tests. `cargo test -p pp-semantic-model`: 28.
- The golden files were read: the mandatory filter is in every statement; a filter is a `CASE WHEN` inside its aggregate; a measure of a dataset reached by a many-to-one join is counted distinct by its key; a shift moves the time member in the selection, the period and the grouping; a ratio of two shifted sides aggregates each and merges them on the keys.

## Not verified

- Any of the SQL on an engine.
- The Doris and Druid SQL by reading: the tests compile it and check the conditions and the mandatory filter in it; only the Presto SQL is a golden file.
- A view with two paths to one dataset.

## Learned

- Everything compiled on the first run, on three engines. The kernel was built for hand-written models of these shapes; a projection that writes the same shapes inherits that.
- The kernel refuses a shifted or accumulated measure without a period. The service has to know before it asks, so the binding file carries it.
- A first version of a refusal test filtered an input that was itself refused in the same test, and found nothing: what is built on a refused metric is skipped, as designed.

## Open

- Whether `version` in `meta` should be the business metric's version, as now, or also the technical metric's.
- Design chapter 11, questions 5 to 7.
