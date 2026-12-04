# Notes

## Done

- `pp-semantic-check` and `ppcube-check plan | run`, with the five kinds of check and the report.

## Verified

- `cargo test -p pp-semantic-check`: P1-CHK-001 to 005.
- P1-CHK-006 by hand on 2026-12-04, three runs each, on Presto 0.296 and Druid 26.0.0 from the images the engine tiers pin, with the conformance fixture: 17 checks pass on the assets as they are, and each of four faults is found by its check and by no other: a grain that is not one (`occurs 2 times`), a join to a key that repeats, a baseline value that is off, an alternative that filters what the primary does not (`no value where the primary has 400`).
- The tool end to end on the same engines: `17 passed, 0 failed, 0 not run` and exit 0; with a wrong baseline value, exit 1.

## Not verified

- Doris: nothing executes on it.
- P1-CHK-006 in CI. It is ignored there until a harness change runs it in the engine tiers.
- Cost on large tables. The fixture has tens of rows.

## Learned

- A member of a cube that is not public can be asked directly, and a filter on a count becomes `HAVING` on all three dialects; no check-only projection was needed.
- Druid names its time column itself, so the engine test gives the time field the expression `__time` there. Assets for Druid will have to do the same; that belongs to the dataset, not to the checks.
- Presto 0.296 gives the month as a timestamp and Druid as an ISO instant; the first seven characters are the month on both.

## Open

- Whether the primary comparison should also go by the dimensions both implementations have. By month is what is built; see design.
- A limit on what a whole-table key check may cost.
