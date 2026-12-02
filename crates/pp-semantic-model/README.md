# pp-semantic-model

The meta-model of the semantic layer: what a dimension, a logical dataset, an analysis view, a business metric and a technical metric look like as documents. The design is [Semantic layer design](../../docs/design/semantic-layer.md), chapter 4.

It does one thing: it reads one document and says everything that is wrong with it, or returns it as a typed asset. It reads no other asset, no file and no engine, so it runs anywhere.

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
| `unique`, `reference` | A name used twice in the document; a name of the document that is not in it, such as a grain that is not a field |
| `values` | A dimension that lists values and also names master data, or does neither |
| `measure_expr`, `additivity`, `filter_values` | A count with an `expr` or another aggregation without; a distinct count called additive; an operator with values it does not take |
| `root`, `empty` | A path of a view that does not start at its root, or takes nothing in |
| `expr`, `alias`, `unused` | An expression that is not arithmetic on names; a name in it that is no input; an input it does not use |
| `window`, `tolerance`, `coverage` | A cumulative metric without, or with two, windows; a tolerance on an exact implementation or none on an approximate one; a period that ends before it starts |

The JSON Schema states the first three rows and nothing more: it allows exactly the structure loading allows, and a test compares the two on every example changed in every place. The rules below those rows relate one key to another and are the loader's alone.

## What it does not check

Whether a name refers to something that exists: the dimension a field stands for, the dataset a join goes to, the measure an input names, the business metric a technical metric implements. That needs the other assets and is the second tier of validation.

## Examples

`tests/assets/` holds one directory a kind, as the asset repository will: `dimensions/`, `datasets/`, `views/`, `metrics/`, `technical-metrics/`. Every key the meta-model states is written in at least one of them; a test fails when a key is added without an example.
