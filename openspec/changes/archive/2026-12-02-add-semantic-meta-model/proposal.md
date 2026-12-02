# Proposal

## Why
The semantic layer is designed and nothing of it is built. Its first principle is that the contract comes before generation: a person or an agent can only write an asset that can be checked. Everything later in phase P1, the validator's further tiers, the asset repository, projection, needs the assets as types and a statement of what a valid document is.

## What Changes
- A new crate, `crates/pp-semantic-model`: the five kinds of asset as types (dimension, logical dataset, analysis view, business metric, technical metric).
- Loading one document, YAML or JSON, with every fault reported together, each with a path, a rule and a reason. This is tier 1 of validation: what one document shows by itself.
- The closed grammar of a derived metric's expression, parsed to a tree.
- The JSON Schema of each kind, derived from the same statement of structure as the check.
- Example assets for an insurance scenario, used as the test corpus.
- `docs/design/semantic-layer.md` 0.4 records what building it settled: every asset carries a version; what tier 1 covers; a technical metric names one view for now; a dataset's measures are aggregates.

## Non-goals
- Tier 2: whether a name resolves to another asset. No catalogue is read.
- Tier 3, the asset repository, change units, projection to the Cube model, a command line, WebAssembly packaging.
- A technical metric on several views, and calculated measures in a dataset.
- Writing an asset back to text.

## Capabilities
### New Capabilities
- `semantic-meta-model`: the structure of the five kinds of asset, the check of one document and its JSON Schema.
### Modified Capabilities
None.

## Impact
New: `crates/pp-semantic-model`. Changed: `docs/design/semantic-layer.md`, `README.md`, `Cargo.lock` (one more workspace member; no new third-party package). Phase P1 of the design; the kernel is not touched and no SQL output changes.
