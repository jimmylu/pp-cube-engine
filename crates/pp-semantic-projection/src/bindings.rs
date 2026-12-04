//! The binding file: for each business metric, the technical metrics that
//! implement it and where each is found in the projected model. The kernel
//! does not read it; the metric service does.

use std::collections::BTreeMap;

use pp_semantic_model::{DataGrain, Exactness, Freshness, Role};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bindings {
    /// The version of this file's own structure.
    pub schema: u32,
    /// By the id of the business metric.
    pub metrics: BTreeMap<String, MetricBinding>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MetricBinding {
    pub version: u32,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<u8>,
    /// The first that fits a request is the one that serves it: larger
    /// priority first, then by id.
    pub implementations: Vec<Implementation>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<f64>,
    pub role: Role,
    pub priority: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub scope: BTreeMap<String, Vec<String>>,
    /// What it computes, expanded to the measures of datasets.
    pub definition: String,
    /// In what that differs from the primary implementation; computed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub differences: Vec<String>,
    /// The same in the author's words, where there is a difference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deviation: Option<String>,
}
