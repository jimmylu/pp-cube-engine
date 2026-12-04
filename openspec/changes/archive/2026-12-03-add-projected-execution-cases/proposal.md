# Proposal

## Why
Projection was shown to compile. Its SQL had been read, not executed, and no Cube had been given a projected model. The design rests on two claims that were therefore unproven: that a projected model returns the right rows on the engines, and that it is a valid Cube model.

## What Changes
- `crates/pp-cube-conformance`: a set of semantic assets over four tables of the insurance fixture (four dimensions, four datasets, one view, eight business and eight technical metrics). Their projection is part of the model every execution case is compiled against.
- Nine execution cases on the projected view, with expected rows computed by hand: a copied measure, a filtered ratio, a derived metric, a shift of a year, a change on the year, a year to date, a metric built on a metric, a filter across datasets, and a security filter. The dataset has a mandatory filter that excludes one fixture row, and every expectation depends on it.
- The three engine tiers execute them, and the Cube Core comparison is given the projected model, with no change to a tier's script.
- `pp-semantic-projection`: `to_yaml`, the model as text without empty keys, which the kernel loads back to the same model.
- The figures the design states follow: 94 cases on Presto and Doris, 91 on Druid; on Druid 61 equal to Cube Core, 3 refused, 27 different.

## Non-goals
- Tier 3 of validation as a product feature (dry runs, reconciliation). These cases are the project's own evidence, not a service.
- A harness change. The tiers read the manifest and needed none.
- Changing an existing case or golden. The existing goldens gain entries and lose none.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `execution-cases`: cases on a projected model.
- `semantic-projection`: the model as text.

## Impact
`crates/pp-cube-conformance` (new module, assets, cases, goldens gain entries, two more workspace dependencies), `crates/pp-semantic-projection` (`to_yaml`), `README.md`, `docs/guide.md`, `docs/design/` (figures, and what is shown about projection). The kernel's crates are not touched; the conformance crate, which verifies, now depends on the two semantic crates.
