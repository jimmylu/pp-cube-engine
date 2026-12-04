# Notes

## Done

- The baseline as a kind of asset, with its checks in both tiers.

## Verified

- `cargo test -p pp-semantic-model`: 33 tests; the two new scenarios passed at their first run.
- Two existing tests changed because their catalogues now hold a baseline: one expects the finding that follows when a view loses the dimension a baseline is sliced by; one gives the new kind a fault so that every kind has one.
- The projected model, its SQL and the binding file did not change. The release record gained one asset and one changed digest.

## Not verified

- A baseline against real numbers. That is reconciliation.

## Learned

- Adding a kind was a matter of the compiler naming each place: every match on the kinds is exhaustive.

## Open

- Whether a row should be able to carry its own tolerance.
