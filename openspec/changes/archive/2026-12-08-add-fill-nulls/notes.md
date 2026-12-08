# Notes

## Done

- An input of a derived metric and the numerator of a ratio may count as zero where they have no value: `fill_nulls_with: 0`. In the meta-model and its JSON Schema, in the effective definition and as a difference of logic, and in the projected model.
- Two metrics that use it among the executed assets, and in the example's store, whose release is written again.
- The Druid dialect declares that it cannot answer another value where a filtered sum has none, and the kernel refuses such a statement for Druid by name. Issue #162 records how Druid could answer it instead.

## Verified

- Every test of the workspace: `check ci: PASSED — 15 steps, 0 skipped, 1557s @ a030be5`, on the branch merged with main after #163 (which updated `serde_json` for two advisories; the first run of this change failed at the `deny` step for that reason alone).
- On the engines, in disposable containers, with expected rows worked out by hand:
  - `check engines-container: PASSED — Presto 0.296, 96 live-compiled manifest cases`, with the four engine tests of the crates above the kernel. A first run was before the refusal for Druid was added to the kernel; it was run again on the merged branch, after the refusal, with the same result.
  - `check doris-container: PASSED — Doris 2.1.8, 96 live-compiled manifest cases`.
  - `check druid-container: PASSED — Druid 26.0.0, 92 live-compiled manifest cases`, the four engine tests, and Cube Core 1.8.28 equal in 61 cases, refusing 3 and writing SQL Druid rejects in 28.
- The two new cases: paid less expenses with the expenses counting as zero gives property 300, where its twin gives no value; the change on the year with the year before counting as zero gives liability 3400 and property 300, where its twin gives none.
- On Druid the data checks report the dry run of the refused metric as not run, with the reason, and pass nothing in its place.

## Not verified

- A technical metric on several views, which does not exist yet (#156). The key is meant to act there as it does for a shifted input, after the facts are merged.

## Learned

- Druid 26 drops a `COALESCE` around `sum(CASE WHEN … END)` and around nothing else that was tried. A statement can run and be wrong, so "it compiles and Cube Core writes the same" is not enough for a new shape: it has to be executed with rows that tell the difference. The first Druid run failed for exactly that reason, on a row the expectation had been worked out for by hand.
- A check of text in the adapter is the only place the kernel can see this: a measure's SQL is text to it.
- Stating the key in the shape of the document, not as a rule on top, kept the JSON Schema and loading in step without an exception in the test that compares them.
