# Proposal

## Why
The meta-model checks one document. Whether a name in it means anything depends on the other assets: the dimension a field stands for, the dataset a join goes to, the measure an input names, the business metric a technical metric implements. This is the second tier of validation in the design, and a candidate has to pass it before review.

## What Changes
- In `crates/pp-semantic-model`: a `Catalogue` of loaded assets, one for each kind and id, and its `check`, which reports every finding of the second tier together, each naming its asset, a path, a rule and a reason.
- What a view offers, resolved: each measure and field with the dataset it comes from and the dimension it stands for. Projection will need the same.
- The rules on several implementations of one business metric that need no data: one primary, and different priorities where coverage overlaps.
- The example assets become one consistent set: every name in them resolves.
- One rule of the first tier is renamed: a view's path that takes nothing in was reported as `empty`, the word also used for empty text; it is now `takes_nothing`. The comparison of schema and loading found the clash once the examples had such a path to change.

## Non-goals
- The effective definition of a technical metric, and with it the rules that compare two implementations' logic (a duplicate, a difference to confirm).
- Reading assets from a directory or a bucket; a catalogue is given loaded assets.
- Released against draft: a catalogue holds one asset for each id. Which assets are released is for the change that builds change units.
- Tier 3, projection, a command line.

## Capabilities
### New Capabilities
- `semantic-catalogue`: assets taken together, and the rules that hold between them.
### Modified Capabilities
None. The renamed rule is not named by a requirement of `semantic-meta-model`.

## Impact
`crates/pp-semantic-model` (a new module, more examples, one rule word), `docs/design/semantic-layer.md`, `README.md`. Phase P1 of the design; the kernel is not touched and no SQL output changes.
