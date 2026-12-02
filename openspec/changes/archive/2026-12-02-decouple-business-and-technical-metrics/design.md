# Design

## Decisions

1. **The dictionary is prose.** A business owner maintains a definition and a formula in words. The cost is stated in the design: no program shows that an implementation computes what the entry says, so reconciliation becomes a condition of release.
2. **The technical metric carries the logic**, because how much logic is needed depends on what the view's measures already contain.
3. **It stays structured.** A closed expression grammar and the kernel's query filter, no SQL: that keeps serving deterministic and makes two implementations comparable.
4. **One implementation is the default.** Neither Cube nor dbt has several hand-written implementations of one metric; where Cube has two sources for a measure, the second is generated. Hand-written ones are where a metric gets two meanings, so a second implementation needs a different profile, an equal effective definition is the normal case, and a different one is an exception a reviewer confirms and reconciliation backs.
5. **dbt's words, not dbt's contract.** The shape is the same as dbt's metric specification from its version 1.12, and familiar words help people and models. That specification changed its structure between versions, and this layer already keeps one hard constraint towards Cube.

## Considered and rejected

- Atomic, derived and composite business metrics, each the factor of the next, with technical metrics matching factor by factor. Rejected by the owner: too many concepts for business owners.
- Keeping version 0.2. Its rule that a measure's qualifiers equal a term's cannot be met when part of the logic is already inside a measure.

## Sources

The comparison with dbt was read from the source of its public documentation on 2026-12-02 (the pages on metrics, derived metrics and cumulative metrics, the blocks for version 1.12 and later).

## Risks

- A form that looks like dbt's and filters differently can mislead. The design holds a table of the differences, and an unknown key is an error.
- Pushing a filter down into a calculated measure is not verified. The design names it as the first golden cases of P1 and says what happens if it cannot be done.
