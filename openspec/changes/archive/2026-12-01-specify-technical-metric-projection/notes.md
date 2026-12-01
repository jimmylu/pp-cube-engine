# Notes

## Done

- `semantic-layer.md` 0.2: the analysis view as a fifth asset; the formula of a business metric; the technical metric and its bindings; the projection; the mapping.

## Verified

- The kernel's answers in 4.3, by a throwaway test against `crates/pp-cube-conformance/fixtures/insurance.yaml` for Presto. The test was removed.
- The example of 4.2 and 4.3 uses members that exist: `claims_overview` takes in `indemnity_paid`, `claim_count` and `paid_at`; `claim_payments.paid_per_claim` is a hand-written measure of the generated shape.

## Not verified

- The same questions on Doris and Druid. The refusals come from the model validator and the planner, before a dialect is involved; the accepted shapes were compiled for Presto only.
- That evaluating a formula in the service on merged rows gives what an engine would. It is P2 work with executed cases.

## Learned

- A view reaches one fact in this baseline. Anything that needs two facts in one statement is a query on cube members, not on views.
- The example already carried the refusal: its portal asks for a ratio of two facts as two measures and divides them itself.

## Open

- Chapter 11, questions 5 and 6 of the design.
