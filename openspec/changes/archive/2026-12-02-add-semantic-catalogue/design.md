# Design

## Where it lives

In `pp-semantic-model`, as the module `catalogue`. The first two tiers need nothing but assets, so they stay in one crate that runs anywhere: a browser, a command line, an agent's tool, the release plane. The third tier needs an engine and will not be here.

## A catalogue is a set of loaded assets

`Catalogue::new` takes assets that passed the first tier. It does not load, and it does not know drafts from released assets: one asset for each kind and id. A kind is a namespace, as a directory is in the asset repository, so a dimension and a metric may share an id.

`check` returns every finding. It does not stop at the first, and a fault does not hide another unless the second cannot be judged without the first: a view whose root is not a dataset is reported once, and a technical metric whose view is missing is not asked about its inputs.

## What follows is reported, not hidden

Breaking one asset makes others wrong: a field that stops standing for a dimension makes a scope that names the dimension wrong. Both are reported. Hiding the second would need a notion of cause the check does not have, and the author of the second asset needs to know.

## Decisions

| Decision | Reason |
| --- | --- |
| An input that is both a measure of the view and a technical metric is refused, not resolved by a preference | A preference would make the meaning of a metric depend on an asset added later |
| A technical metric's id is not a member of its view | Its projection adds a measure of that name to the view |
| A technical metric used as an input is on the same view | A view reaches one fact; an input from another view cannot be one measure with the rest |
| Additivity through a technical metric: one input passes its answer on, anything calculated is non-additive | A ratio or a difference is not something to add up over time |
| Coverage that touches at one day overlaps | Both ends are inclusive |
| Names of business metrics are compared without case and outer spaces, nothing more | Exact duplicates are certain; anything cleverer is a hint, and hints belong to search |
| A deprecated implementation is left out of the comparison of priorities, and may not be primary only because it has one role | It serves nothing |

## Not done here

The rules of the design's 4.5 that compare the logic of two implementations need the effective definition, which is its own change. Until then two implementations with the same logic and profile are not reported.

## Risks

- `version` reports a technical metric that implements another version than the business metric has. Whether that blocks a release or marks for review is the release plane's to decide; here it is a finding like any other.
