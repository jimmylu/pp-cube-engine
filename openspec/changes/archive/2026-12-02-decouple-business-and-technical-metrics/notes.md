# Notes

## Done

- `semantic-layer.md` 0.3: the business metric as a dictionary entry; the technical metric with expression, filters and shifts; projection; several implementations; the scope of the consistency promise.

## Verified

- The members the examples use exist: the view `claims_overview` and the measures `paid_amount`, `indemnity_paid`, `claim_count`; the dimension `payment_type` is in the cube of payments and not yet in that view, which the design says.
- The four shapes the design calls existing are in `crates/pp-cube-conformance/fixtures/insurance.yaml`: `indemnity_paid` (a filtered sum), `paid_per_claim` (a `number` over two cubes), `written_premium_prior_year` (a shift of a year), `written_premium_ytd` (a year-to-date window).
- The words taken from dbt, against the source of its documentation for version 1.12 and later.

## Not verified

- A filter on a calculated measure, and a filter whose member is in another cube than the measure. Named in 4.3 as the first golden cases of P1.
- What the kernel answered in 4.3 was compiled for Presto only, as recorded in the previous change.

## Learned

- dbt's specification from 1.12 has no separate measure: a simple metric states its aggregation and column. Here aggregation stays in the dataset's measure, which is why an input is a measure and not a metric.

## Open

- Chapter 11, questions 5 to 7 of the design.
