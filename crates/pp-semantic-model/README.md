# pp-semantic-model

The meta-model of the semantic layer: what a dimension, a logical dataset, an analysis view, a business metric and a technical metric look like as documents. The design is [Semantic layer design](../../docs/design/semantic-layer.md), chapter 4.

It does two things. It reads one document and says everything that is wrong with it, or returns it as a typed asset. And it takes loaded assets together and says what does not hold between them. It reads no file and no engine, so it runs anywhere.

```rust
use pp_semantic_model::{json_schema, load, AssetKind};

match load(AssetKind::TechnicalMetric, text) {
    Ok(asset) => println!("{} version {}", asset.id(), asset.version()),
    Err(issues) => {
        for issue in issues {
            // /inputs/1: The expression does not use `paid_prior` [unused]
            println!("{issue}");
        }
    }
}

let schema = json_schema(AssetKind::TechnicalMetric); // for a form, or for a model
```

## What it checks

An issue has a `path` (the keys from the top of the document), a `rule` (a stable word) and a `message`. All issues of a document are reported together.

| Rule | Says |
| --- | --- |
| `syntax` | The text is not YAML or JSON, or writes a key twice |
| `type`, `required`, `unknown_key` | A value of the wrong kind; a key missing; a key the kind does not have |
| `value`, `format`, `empty`, `minimum`, `min_items` | A word outside its closed set; a name, day or length of time badly written; empty text; a number too small; a list too short |
| `unique`, `reference` | A name used twice in the document; a name of the document that is not in it, such as a grain or the `expr` of a measure that is not a field |
| `values` | A dimension that lists values and also names master data, or does neither |
| `measure_expr`, `additivity`, `filter_values` | A count with an `expr` or another aggregation without; a distinct count called additive; an operator with values it does not take |
| `root`, `takes_nothing` | A path of a view that does not start at its root, or takes nothing in |
| `expr`, `alias`, `unused` | An expression that is not arithmetic on names; a name in it that is no input; an input it does not use |
| `window`, `tolerance`, `coverage` | A cumulative metric without, or with two, windows; a tolerance on an exact implementation or none on an approximate one; a period that ends before it starts |

The JSON Schema states the first three rows and nothing more: it allows exactly the structure loading allows, and a test compares the two on every example changed in every place. The rules below those rows relate one key to another and are the loader's alone.

## Assets together

A `Catalogue` holds loaded assets, one for each kind and id. Its check is the second tier: the names in the assets resolve, and the rules that hold between assets are kept.

```rust
use pp_semantic_model::Catalogue;

let catalogue = Catalogue::new(assets);
for finding in catalogue.check() {
    // technical-metrics/tm_paid_total /input: `paid_sum` is neither a measure of the view ... [unresolved]
    println!("{finding}");
}
let offered = catalogue.view_members(catalogue.view("claims_overview").unwrap());
```

A finding names its asset and carries an issue as above.

| Rule | Says |
| --- | --- |
| `repeated` | Two assets of one kind and id |
| `unresolved` | A name that is not there: a dimension, a dataset, a key of a join, a member of a view, a business metric, a view |
| `type_mismatch` | A field and the dimension it stands for, or the two ends of a join key, of different data types |
| `cycle` | A dimension among its own ancestors; a technical metric built on itself |
| `join`, `dimension_twice` | A step of a view's path that is no join; a dimension two fields of one view stand for |
| `version` | A technical metric that implements another version than its business metric has |
| `ambiguous`, `other_view` | An input that is a measure and also a technical metric, or a technical metric named as a member of its view; an input that is a technical metric of another view |
| `not_time`, `not_additive` | A time member that is not a time field; a cumulative metric over what cannot be summed over time |
| `scope` | Coverage that names a dimension the view has no field for, or a value the dimension does not list |
| `primary`, `priority` | A second primary implementation; two implementations that can hold the same data with one priority |
| `same_name` | Two business metrics called the same |

## What it does not check

Whether two implementations of one business metric compute the same: that needs their effective definitions and is not built. Whether the data agrees with what the assets say (a grain that is unique, a join's cardinality, a baseline): that needs an engine and is the third tier.

## Examples

`tests/assets/` holds one directory a kind, as the asset repository will: `dimensions/`, `datasets/`, `views/`, `metrics/`, `technical-metrics/`. Every key the meta-model states is written in at least one of them; a test fails when a key is added without an example.
