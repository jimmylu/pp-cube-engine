//! What a caller gets: rows by dimension and metric, and what they rest on.

use pp_semantic_metric::{ColumnKind, Considered, MetricQuery};
use pp_semantic_projection::Implementation;
use serde::Serialize;
use serde_json::Value;

/// One column of an answer, named by what the caller asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnswerColumn {
    /// The id of the dimension or of the business metric.
    pub id: String,
    pub kind: ColumnKind,
}

/// The release an answer was computed on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleaseBasis {
    pub line: String,
    pub version: String,
    pub model_digest: String,
    pub bindings_digest: String,
}

/// The business metric, as that release has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MetricBasis {
    pub id: String,
    pub version: u32,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<u8>,
}

/// The statement that ran, by what identifies it. Not its text: the Cube
/// query and the release give it again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatementBasis {
    pub data_source: String,
    pub engine: String,
    /// The kernel's fingerprint of the compilation.
    pub fingerprint: String,
    pub sql_digest: String,
    pub parameters: usize,
}

/// What an answer rests on.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Basis {
    pub release: ReleaseBasis,
    pub metric: MetricBasis,
    /// The implementation that answered, with what it computes and in what
    /// it differs from the primary one.
    pub implementation: Implementation,
    /// Every implementation, and why each was or was not taken.
    pub considered: Vec<Considered>,
    /// The query as it was asked.
    pub query: MetricQuery,
    pub cube_query: Value,
    pub timezone: String,
    pub statement: StatementBasis,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Answer {
    pub columns: Vec<AnswerColumn>,
    /// Dimension values as the engine has them; a time as
    /// `2026-01-01T00:00:00`, the start of its span; the metric as a number.
    /// A value there is none of is `null`.
    pub rows: Vec<Vec<Value>>,
    pub basis: Basis,
}

impl Answer {
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }
}
