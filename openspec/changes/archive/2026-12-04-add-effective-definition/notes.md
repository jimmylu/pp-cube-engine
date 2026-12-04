# Notes

## Done

- Effective definitions, differences from the primary, and four rules on them.
- The binding file says what each implementation computes.

## Verified

- `cargo test -p pp-semantic-model`: 31 tests; the new scenarios passed at their first run.
- The goldens: the binding file gains `definition` for every implementation and `differences` and `deviation` for one; the projected model and the Presto SQL gain the new example; no SQL of an existing metric changed.
- The comparison of schema and loading covers the new key.

## Not verified

- That a difference of `source` between two real tables is the same quantity. It cannot be, here.
- The rules on a catalogue larger than the examples.

## Learned

- The examples had one case of two implementations, and it passed every rule before and after, because the second was the same measure with another profile. The new example is the first that differs.
- One existing test broke a primary's input on purpose and expected two findings. The other implementation of the same business metric, untouched, now reported an undeclared difference: the rule working as intended. The test changes both.

## Open

- Whether arithmetic should be normalized before it is compared.
- Design chapter 11, questions 5 to 9.
