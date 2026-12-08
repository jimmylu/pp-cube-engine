# Proposal

## Why
A calculation on an input that has no value has none: paid less expenses is empty for a line that paid no expense, and a change on the year is empty where there is no year before. The owner decided on 2026-12-07 that an input may say that it counts as zero there (semantic layer design, decision 26; issue #159), and asked for it to be built first.

## What Changes
- `pp-semantic-model`: an input of a derived metric and the numerator of a ratio may carry `fill_nulls_with: 0`. Zero is the only value; a denominator and the input of a simple or a cumulative metric do not have the key, and the JSON Schema says the same. The effective definition says `or 0` at that input, and that one implementation counts as zero and the primary does not is a difference of logic, of a new kind `fill`.
- `pp-semantic-projection`: the measure of the calculation reads such an input as `COALESCE(…, 0)`; nothing else is generated for it.
- `pp-cube-dialect`, `pp-cube-adapter`, the Druid dialect's data: Druid 26 drops a `COALESCE` around a sum written with `CASE`, which is how Cube writes a filtered sum, so there the zero would not be given and nothing would say so. The Druid dialect declares that it cannot answer another value where a filtered sum has none, and the kernel refuses such a statement for Druid by name. The owner chose this on 2026-12-08 over a workaround written into every engine's SQL and over a change of how Druid's filtered measures are written.
- `pp-cube-conformance`: two technical metrics that count an input as zero among the executed assets, one with a filtered input and one with an input shifted by a year, and a case for each: the shifted one on the three engines, the filtered one on Presto and Doris and refused for Druid. The example's store holds the same assets, so its release is written again.
- Design: `semantic-layer.md` 0.24, where the key is and why; the figures of the execution cases in `engine-design.md` 0.7 and `engine-kernel.md` 0.14, with their translations, the README and the guide.

## Non-goals
- Making Druid answer a filtered sum that counts as zero. Writing its filtered measures with `FILTER` would, and changes the SQL of every filtered measure on Druid away from Cube Core's; recorded as an issue.
- A value other than zero, or a default for a whole metric: decided against.
- A technical metric on several views (#156), where an input has no value because another fact has no row for a key. The key will mean the same there.
- The key on a simple or a cumulative metric: there is no calculation for the zero to keep.

## Impact
An asset may have one more key; no asset that was valid stops being so. Golden files gain the new metrics and cases and lose nothing. On Druid a statement that was compiled and answered without its replacement is now refused: one that wraps a filtered sum in `COALESCE`, `NVL` or `IFNULL`, in a model written by hand as well. The digests of the example's release change, since it holds more assets.
