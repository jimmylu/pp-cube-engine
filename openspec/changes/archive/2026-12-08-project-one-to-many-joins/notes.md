# Notes

## Done
- A dataset may declare a `one_to_many` join; the projection writes it as the kernel's `one_to_many`; the data check of a join key asks the side that has to be unique.

## Verified
- Every test of the workspace (`scripts/check.sh ci`).
- The projected model of a one_to_many join passes the kernel's validation and compiles for Presto and Doris.

## Not verified
- Druid: the kernel refuses the join there by name until it has executed at size (issue #160, stage 2).
- The product surface that says what a one_to_many join means where it is declared; designed, not built.

## Learned
- The plan of the checks needed no new kind of check: a join key is asked on a side, and the relationship decides which side. The id of a source-side check was already there for a one-to-one join.
