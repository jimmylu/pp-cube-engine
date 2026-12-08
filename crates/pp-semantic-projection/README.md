# pp-semantic-projection

Projection: from a catalogue of semantic assets to the Cube model the kernel compiles, and the binding file the metric service reads. The design is [Semantic layer design](../../docs/design/semantic-layer.md), 4.3 and 4.4.

```rust
use pp_semantic_projection::project;

match project(&catalogue) {
    Ok(projection) => {
        let model = projection.model;       // a plain Cube model
        let bindings = projection.bindings; // serializes to bindings.json
    }
    Err(findings) => { /* the catalogue's findings, or what could not be projected */ }
}
```

It is a function of the catalogue: the same assets give the same model, in whatever order they were given. It reads no file and no engine.

## What becomes what

| Asset | Cube model |
| --- | --- |
| Dataset | A cube that is not public: a dimension for each field, the grain as primary key, a measure for each measure, a join for each join |
| Mandatory filter | The cube's `sql`: `SELECT * FROM table WHERE …` |
| Analysis view | A view with the paths, measures and fields it names |
| `simple` technical metric | A copy of its measure under the metric's name |
| Input with a `filter` | A copy of the measure with the conditions added |
| Input with `offset_window` | A `number` measure with `multi_stage` and `time_shift` |
| Input with `fill_nulls_with: 0` | Nothing of its own: the calculation reads it as `COALESCE(…, 0)` |
| `cumulative` | A copy of the measure with `rolling_window` |
| `ratio`, `derived` | A `number` measure in the view's root cube; a division by zero gives no value |

The measure of a technical metric has the metric's id as its name, is taken into the view, and carries `meta` naming the technical metric, the business metric and its version. Measures generated for a filter or a shift are named `<metric>__<alias>_filtered` and `<metric>__<alias>_shifted`; they are in no view, so no caller can ask for them.

## What is refused

A catalogue with findings is not projected; its findings are returned. Beyond that:

| Rule | Says |
| --- | --- |
| `not_projectable` | A filter with an operator that is not projected yet, or on a time field, or with a value that is not a number, a boolean or safe text; a filter on an input that is calculated; a filter or a shift across datasets that do not reach each other; a mandatory filter on a field that is an expression |
| `name_taken` | A measure the projection would generate has the name of a member the dataset already has |
| `cube_model` | The kernel's own validation does not accept the projected model |

What is built on a refused metric is not reported a second time.

## The binding file

For each business metric: its technical metrics, larger priority first, and for each of them the member to ask the kernel for, the time member, whether a query needs a period, the member that stands for each dimension, the data source, the profile and the coverage.

## The model as text

`to_yaml(&projection.model)` gives the model as YAML without keys that say nothing; the kernel loads it back to the same model, and Cube reads it as its own.

## What is shown

The tests here compile every example metric for Presto, Doris and Druid, and hold the Presto SQL, the projected model and the binding file as golden files.

Execution is shown by the conformance crate: assets over its insurance fixture are projected into the model its cases are compiled against, and nine cases on the projected view run on the three engines with expected rows computed by hand. Cube Core is given the same model, and on Presto its SQL equals the kernel's.
