# Notes

## Done

- `Catalogue` and its check: the second tier of validation.
- The examples resolve among themselves: 32 documents, no finding.

## Verified

- `cargo test -p pp-semantic-model`: 28 tests, 12 of them of the catalogue.
- Each rule is shown both ways where it has two: reported when broken, not reported at its edge (a parent that points into a cycle, coverage apart in time or scope, a deprecated implementation, a metric repeating its own name).

## Not verified

- The catalogue on more than the examples: a few dozen assets. Its checks are linear in the assets but for the comparison of implementations of one metric, which is pairwise.

## Learned

- Three of the cases first written for the catalogue's tests were refused by the first tier before the catalogue saw them (a path written twice, a path that no longer starts at the root). The tiers do not overlap; a test of the second has to stay valid for the first.
- A larger set of examples found a fault of the previous change: two rules shared the word `empty`. It showed only once an example had a path that could be emptied.

## Open

- Whether a technical metric may carry a filter on an input that is itself a technical metric. The catalogue allows it; projection will have to push the filter down or refuse.
