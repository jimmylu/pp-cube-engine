//! A projected model as the text a model store holds.

use pp_cube_model as cube;
use serde_norway::Value;

/// Without the keys that say nothing: a key with no value, and an empty list.
fn strip(value: Value) -> Value {
    match value {
        Value::Mapping(entries) => Value::Mapping(
            entries
                .into_iter()
                .filter_map(|(key, value)| match strip(value) {
                    Value::Null => None,
                    Value::Sequence(items) if items.is_empty() => None,
                    value => Some((key, value)),
                })
                .collect(),
        ),
        Value::Sequence(items) => Value::Sequence(items.into_iter().map(strip).collect()),
        other => other,
    }
}

/// The model as YAML, as a person would write it: keys in the order of the
/// model's types, and no key that only says "nothing". The kernel loads it
/// back to the same model, and Cube reads it as a model of its own.
pub fn to_yaml(model: &cube::Model) -> String {
    // A model is plain data; it has nothing a YAML document cannot hold.
    let value = serde_norway::to_value(model).unwrap_or(Value::Null);
    serde_norway::to_string(&strip(value)).unwrap_or_default()
}
