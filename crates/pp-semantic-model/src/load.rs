//! Loading one asset document: its structure is checked first, in full, and
//! only a document without a fault becomes a typed asset.

use std::fmt;

use serde_json::Value;

use crate::asset::{Asset, AssetKind};
use crate::{kinds, rules, shape};

/// One thing wrong with a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// Where, as the keys and positions from the top of the document:
    /// `/inputs/1/filter/0/operator`. Empty for the document as a whole.
    pub path: String,
    /// What was broken, as a stable word a program can act on.
    pub rule: String,
    /// The reason, for a person or a model to read.
    pub message: String,
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = if self.path.is_empty() {
            "/"
        } else {
            &self.path
        };
        write!(f, "{path}: {} [{}]", self.message, self.rule)
    }
}

/// Loads an asset of `kind` from YAML or JSON text. Every fault of the
/// document is reported, not the first one only.
pub fn load(kind: AssetKind, text: &str) -> Result<Asset, Vec<Issue>> {
    let syntax = |message: String| {
        vec![Issue {
            path: String::new(),
            rule: "syntax".to_owned(),
            message,
        }]
    };
    // Read as YAML first: its reader refuses a key written twice, where a
    // reader of JSON values would keep the last one without a word.
    let document: serde_norway::Value =
        serde_norway::from_str(text).map_err(|error| syntax(error.to_string()))?;
    let document = serde_json::to_value(document).map_err(|error| syntax(error.to_string()))?;
    load_value(kind, &document)
}

/// Loads an asset of `kind` from a document already parsed.
pub fn load_value(kind: AssetKind, document: &Value) -> Result<Asset, Vec<Issue>> {
    let mut issues = Vec::new();
    shape::check(document, &kinds::shape(kind), "", &mut issues);
    if !issues.is_empty() {
        return Err(issues);
    }
    let asset = typed(kind, document).map_err(|error| {
        // The shape was accepted, so this is a fault of the meta-model: the
        // types and the statement of their structure disagree.
        vec![Issue {
            path: String::new(),
            rule: "internal".to_owned(),
            message: format!("The document passed the check and could not be read: {error}"),
        }]
    })?;
    rules::check(&asset, document, &mut issues);
    if issues.is_empty() {
        Ok(asset)
    } else {
        Err(issues)
    }
}

fn typed(kind: AssetKind, document: &Value) -> Result<Asset, serde_json::Error> {
    use serde::Deserialize;
    Ok(match kind {
        AssetKind::Dimension => Asset::Dimension(Deserialize::deserialize(document)?),
        AssetKind::Dataset => Asset::Dataset(Deserialize::deserialize(document)?),
        AssetKind::View => Asset::View(Deserialize::deserialize(document)?),
        AssetKind::BusinessMetric => Asset::BusinessMetric(Deserialize::deserialize(document)?),
        AssetKind::Baseline => Asset::Baseline(Deserialize::deserialize(document)?),
        AssetKind::TechnicalMetric => Asset::TechnicalMetric(Deserialize::deserialize(document)?),
    })
}

/// The JSON Schema of `kind`. It allows the structure `load` allows; the
/// rules that relate one key to another are `load`'s alone.
pub fn json_schema(kind: AssetKind) -> Value {
    let mut schema = shape::schema(&kinds::shape(kind));
    schema["$schema"] = Value::from("https://json-schema.org/draft/2020-12/schema");
    schema["title"] = Value::from(match kind {
        AssetKind::Dimension => "Dimension",
        AssetKind::Dataset => "Logical dataset",
        AssetKind::View => "Analysis view",
        AssetKind::BusinessMetric => "Business metric",
        AssetKind::Baseline => "Baseline",
        AssetKind::TechnicalMetric => "Technical metric",
    });
    schema
}
