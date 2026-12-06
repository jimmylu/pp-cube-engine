# Proposal

## Why
A query by business metric can be planned, and nothing runs the plan. Until a number comes back, "define, release and compute close within the project" is not true, and the planner has never met an engine. This is the second change of the compute loop whose order the owner confirmed on 2026-12-05.

## What Changes
- A crate `pp-semantic-compute` and a tool `ppcube-metric` with `plan` and `compute`.
- A release opened to compute on, held to the digests its record states.
- `compute`: the plan, compiled by the kernel for the engine of the implementation's data source, executed by `pp-semantic-execute`, answered with columns named by dimension and metric, times and numbers in one form on every engine.
- The basis with every answer: release, metric, implementation, every implementation considered, the query, the Cube query, the statement by fingerprint and digest.
- A plan's rows have one order: time, then the dimensions as asked. The plan's golden gains `order`.
- The designs: `semantic-layer.md` 0.16 (7.1, steps 5 to 7 as built), `engine-kernel.md` 0.11 (a thirteenth crate), and their translations.

## Non-goals
- A service interface and clients: after execution on Doris.
- An execution record that is kept, and asking for a basis by its number.
- A caller's identity: row-level scope, quotas, masking, output limits beyond the query's own.
- Which release is in effect; switching and rollback.
- Doris: nothing executes on it; computing there says so.
- The engine tests in the remote engine tiers: the harness lists the crates it runs, and a harness change travels alone.

## Capabilities
### New Capabilities
- `metric-compute`: a query by business metric computed on a release, and its basis.
### Modified Capabilities
- `metric-plan`: the rows of a plan have an order.

## Impact
New `crates/pp-semantic-compute`. `crates/pp-semantic-metric`: the Cube query of a plan with a grouping has `order`. Two designs and their translations, three READMEs. The kernel, projection, release and `pp-semantic-execute` are not touched.
