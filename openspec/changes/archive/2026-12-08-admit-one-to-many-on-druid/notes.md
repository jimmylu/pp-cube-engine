# Notes

## Done
- Druid answers a `one_to_many` join: the four cases over the join are in its manifest and execute on Druid 26.0.0. The fifth, the repeated cube's sum by a category alone, is left to Presto and Doris.
- The refusal of a dialect that declares it cannot answer the join stays in the kernel, and is tested with a dialect built from the Druid templates.

## Verified
- The Druid container tier: `check druid-container: PASSED — Druid 26.0.0, 96 live-compiled manifest cases (B0-DRUID-004); 4 engine tests ...; Cube Core 1.8.28 Druid SQL and parameters equal the kernel's but for Cube's default row limit in 64 cases; Cube Core refuses 3 and writes SQL Druid rejects in 29 (B0-DRUID-003)`.
- Beyond the fixture's size, on a disposable Druid 26.0.0 with 50 000 sales over 200 channels, the four compiled cases of the join returned what the rows say: the count of the repeated cube by category, the fact's measure by the channel, both sides by category, and the filtered sum. That run is a throwaway script and is not in the repository.
- Every test of the workspace (`scripts/check.sh ci`).

## Not verified
- A production-size execution: the run above is 50 000 rows, which is beyond the shared fixture and not what a production table holds. The design's condition for this stage was an execution at a real size; the owner may hold the stage on that ground.

## Learned
- One of the four cases leaves Cube Core's SQL, for the `FULL JOIN` merge that already held for other Druid cases. The other three are equal to it.
- The kernel's Druid template groups an ordered statement over common table expressions, which Cube Core does not. A case whose statement is such a one can then be neither equal to Cube Core nor stated as different, since Druid runs Cube Core's. Narrowing the grouping broke the rolling windows, which need it. The way out was to ask that shape beside another measure, where the merge gives the relation.
- The first expectations of two cases were wrong, and the engine said so: a channel without a sale is a category of its own, with its budget and no amount. That is what the design says a `one_to_many` join reads, and a case that groups by a dimension of the fact has to expect it. The order is by a measure and then by the category, since engines do not agree on where a category that is not there comes.
