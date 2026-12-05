//! Why a query is not answered, and why an implementation was or was not
//! taken, as values a program can read.

use std::fmt;

use pp_semantic_model::{Freshness, Role};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalCode {
    /// The query is not one: a key, a day or a value is not what it has to be.
    InvalidQuery,
    /// The release has no business metric of that id.
    UnknownMetric,
    /// No metric of the release can be asked by that dimension.
    UnknownDimension,
    /// A time dimension was asked as a grouping or in a filter.
    TimeDimension,
    /// The metric has no implementation of the id the query names.
    UnknownImplementation,
    /// No implementation of the metric can answer the query.
    NoImplementation,
}

/// Why there is no plan.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Refusal {
    pub code: RefusalCode,
    pub message: String,
    /// The place in the query the refusal is about, such as `filters[0].dimension`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// For `no_implementation`: each implementation and why it does not fit.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub considered: Vec<Considered>,
}

impl Refusal {
    pub(crate) fn new(code: RefusalCode, at: &str, message: String) -> Self {
        Refusal {
            code,
            message,
            at: (!at.is_empty()).then(|| at.to_owned()),
            considered: Vec::new(),
        }
    }

    pub(crate) fn invalid(at: &str, message: impl Into<String>) -> Self {
        Self::new(RefusalCode::InvalidQuery, at, message.into())
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.at {
            Some(at) => write!(f, "{at}: {}", self.message)?,
            None => f.write_str(&self.message)?,
        }
        for one in &self.considered {
            let reasons: Vec<String> = one.reasons.iter().map(ToString::to_string).collect();
            write!(f, "\n  {}: {}", one.technical_metric, reasons.join("; "))?;
        }
        Ok(())
    }
}

impl std::error::Error for Refusal {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// It answers the query.
    Chosen,
    /// It could answer the query; one before it does.
    Fits,
    DoesNotFit,
}

/// One implementation of the metric, in the order they are tried.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Considered {
    pub technical_metric: String,
    pub version: u32,
    pub role: Role,
    pub priority: i64,
    pub outcome: Outcome,
    /// Why it does not fit; empty when it does.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<Reason>,
}

/// Why an implementation cannot answer a query.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Reason {
    /// A deprecated implementation serves nothing.
    Deprecated,
    /// The query names another implementation.
    NotRequested,
    /// The view has no field for a dimension the query uses.
    DimensionNotSupported { dimension: String },
    /// It is shifted or accumulated over time, and the query has no period.
    PeriodRequired,
    /// It covers part of time only, and the query has no period.
    CoverageNeedsPeriod,
    /// The period of the query is not within the days it covers.
    PeriodNotCovered {
        #[serde(skip_serializing_if = "Option::is_none")]
        from: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
    /// It covers some values of a dimension, and the query is not held to
    /// those by an `equals` filter.
    ScopeNotCovered {
        dimension: String,
        values: Vec<String>,
    },
    /// The query needs an exact value.
    NotExact,
    /// The query needs fresher data.
    NotFreshEnough { freshness: Freshness },
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reason::Deprecated => f.write_str("it is deprecated"),
            Reason::NotRequested => f.write_str("the query names another implementation"),
            Reason::DimensionNotSupported { dimension } => {
                write!(f, "it cannot be asked by `{dimension}`")
            }
            Reason::PeriodRequired => {
                f.write_str("it is counted over time and needs a period")
            }
            Reason::CoverageNeedsPeriod => {
                f.write_str("it covers part of time only and needs a period")
            }
            Reason::PeriodNotCovered { from, to } => write!(
                f,
                "it covers {} to {} only",
                from.as_deref().unwrap_or("the beginning"),
                to.as_deref().unwrap_or("now")
            ),
            Reason::ScopeNotCovered { dimension, values } => write!(
                f,
                "it covers `{dimension}` {} only, and the query is not held to that by an equals filter",
                values.join(", ")
            ),
            Reason::NotExact => f.write_str("it is approximate"),
            Reason::NotFreshEnough { freshness } => {
                let freshness = match freshness {
                    Freshness::Realtime => "realtime",
                    Freshness::Intraday => "intraday",
                    Freshness::Daily => "daily",
                };
                write!(f, "its data is {freshness}")
            }
        }
    }
}
