//! The binding file: for each business metric, the technical metrics that
//! implement it and where each is found in the projected model. The kernel
//! does not read it; the metric service does.

use std::collections::BTreeMap;

use pp_semantic_model::{DataGrain, DimensionKind, Exactness, Freshness, Role};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Bindings {
    /// The version of this file's own structure.
    pub schema: u32,
    /// By the id of the business metric.
    pub metrics: BTreeMap<String, MetricBinding>,
    /// Every dimension an implementation can be asked by, by its id.
    #[serde(default)]
    pub dimensions: BTreeMap<String, DimensionBinding>,
}

impl Bindings {
    /// Reads a binding file as a release wrote it.
    pub fn read(text: &str) -> Result<Bindings, String> {
        let bindings: Bindings = serde_json::from_str(text)
            .map_err(|error| format!("The binding file cannot be read: {error}"))?;
        if bindings.schema != 1 {
            return Err(format!(
                "The binding file has schema {}, and 1 is what is read",
                bindings.schema
            ));
        }
        Ok(bindings)
    }
}

/// What the service needs of a dimension to check a query by it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct DimensionBinding {
    pub name: String,
    /// A time dimension is asked by a period and a granularity, not as a
    /// grouping of its values.
    #[serde(rename = "type")]
    pub kind: DimensionKind,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct MetricBinding {
    pub version: u32,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precision: Option<u8>,
    /// The first that fits a request is the one that serves it: larger
    /// priority first, then by id.
    pub implementations: Vec<Implementation>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Implementation {
    pub technical_metric: String,
    pub version: u32,
    pub view: String,
    /// The member to ask the kernel for: `view.measure`.
    pub member: String,
    /// The time member a query on this metric uses: `view.field`.
    pub time: String,
    /// Whether the metric is shifted or accumulated over time, so that a
    /// query without a period on `time` has no meaning and is refused.
    pub time_required: bool,
    /// For each dimension the view reaches, the member that stands for it.
    pub dimensions: BTreeMap<String, String>,
    pub data_source: String,
    pub grain: DataGrain,
    pub freshness: Freshness,
    pub exactness: Exactness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<f64>,
    pub role: Role,
    pub priority: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub scope: BTreeMap<String, Vec<String>>,
    /// What it computes, expanded to the measures of datasets.
    pub definition: String,
    /// In what that differs from the primary implementation; computed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub differences: Vec<String>,
    /// The same in the author's words, where there is a difference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deviation: Option<String>,
}
