# Notes

## Done

- `pp-semantic-compute` and `ppcube-metric plan | compute`: a query by business metric computed on a release and answered with its basis. The rows of a plan have an order.

## Verified

- `cargo test -p pp-semantic-compute`: P2-COMP-001 to 004, the engine a stand-in that answers as Presto and as Druid write their rows.
- P2-COMP-005 by hand on 2026-12-06 on Presto 0.296 and Druid 26.0.0, from the images the engine tiers pin and with the tiers' own loaders for the fixture: both passed at their first run. Paid by line of all time is 3400, 5450 and 300; severity in 2026 is 3000, 2250 and 300; motor by month adds up to 4750, the year's value; the tool prints the library's answer.
- The planned Cube queries, with their order, still compile for the three dialects (P2-PLAN-002).

## Not verified

- P2-COMP-005 in CI: the harness lists the crates whose engine tests the tiers run, and this crate is not on the list yet.
- Doris. Large results; the fixture has tens of rows.

## Learned

- Presto writes a time with a space and a decimal as text; Druid writes an instant with a zone and numbers as numbers. One form of an answer has to be made, it does not come by itself.
- The engine tiers' scripts could be driven by hand to run one more crate's tests on their engines, without changing them.

## Open

- A metric that needs more digits than a float holds.
- Whether the basis should hold the time the data is of; nothing in a release or an answer knows it yet.
