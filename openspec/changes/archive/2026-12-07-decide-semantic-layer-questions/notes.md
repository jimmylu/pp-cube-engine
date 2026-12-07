# Notes

## Done
- The eight open questions of the semantic layer design decided by the owner and written into the design. Nothing is open in chapter 11.

## Verified
- The test of design documents: each document and its translation have the same headings and version.
- What the design says of the kernel is either in the table of 4.3 already, or said to be asked by cases before it is built.

## Not verified
- Upstream's tests were read, not run. Two statements about the `one_to_many` join are inferences; see the change's design.

## Learned
- The adapter's answer to "which cubes are repeated" follows joins one way, which is right for the baseline as it is. The planner trusts that answer, so it is the first thing to rewrite and to test when `one_to_many` is admitted.
