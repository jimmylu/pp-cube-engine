# Proposal

## Why
A released metric can be compiled only by someone who knows the view and the measure the projection gave it, and who picks among several implementations by hand. Nothing takes a query by business metric. The design's metric service starts with that: check the query, choose the implementation, write the Cube query (7.1, steps 3 and 4). The owner confirmed on 2026-12-05 the order of this stage, the compute loop; this is its first change.

## What Changes
- A crate `pp-semantic-metric`: the contract of a query by business metric, and `plan(bindings, query)`, a function that reaches nothing.
- A plan: the implementation that answers, every implementation with why it was or was not taken, the Cube query on the view, and what each member asked for is to the caller.
- A refusal as a value: a code, the place in the query, and the reasons of each implementation.
- The binding file lists the dimensions implementations can be asked by, with name and type, and can be read back (`Bindings::read`). Its golden gains that table; the release record's golden changes in the digest of the binding file.
- The designs: `semantic-layer.md` 0.15 (7.1 as built; 4.4), `engine-kernel.md` 0.10 (a twelfth crate), and their translations.

## Non-goals
- Executing a plan, and its result and basis: the next change.
- A service interface: after execution on Doris.
- A metric on several views (open question 5 of the design); additivity and cardinality checks.
- Permissions as a condition of the choice. The decision is external and not there yet.
- Which release is in effect: the caller gives a binding file.
- Operators beyond `equals` and `notEquals`; filters on time dimensions.

## Capabilities
### New Capabilities
- `metric-plan`: a query by business metric, and how it is answered.
### Modified Capabilities
- `semantic-projection`: the binding file lists dimensions and is read back.

## Impact
New `crates/pp-semantic-metric`, which depends on `pp-semantic-projection` and `pp-semantic-model` and not on the kernel. `crates/pp-semantic-projection`: `Bindings` gains `dimensions` and `read`. `crates/pp-semantic-model`: the kind of a dimension can be written out. Two goldens, two designs and their translations, the top README. The kernel and the projected model are not touched.
