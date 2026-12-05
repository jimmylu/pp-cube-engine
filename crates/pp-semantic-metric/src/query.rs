//! The query a caller writes: a business metric, the dimensions to see it
//! by, a period, filters, and what is needed of an implementation.

use pp_semantic_model::{Exactness, Freshness};
use serde::{Deserialize, Serialize};

use crate::refusal::Refusal;

/// More rows than this are not asked for in one query.
pub const MAX_LIMIT: u32 = 50_000;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MetricQuery {
    /// The id of a business metric.
    pub metric: String,
    /// The ids of the dimensions to group by.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimensions: Vec<String>,
    /// The period, by the time the metric is counted by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<Time>,
    /// All of them hold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<Filter>,
    #[serde(default, skip_serializing_if = "Needs::is_empty")]
    pub needs: Needs,
    /// One implementation and no other: to reconcile or to investigate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub implementation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// The time zone days and granularities are in; UTC when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Time {
    /// The first day, as `2026-01-31`.
    pub from: String,
    /// The last day, included.
    pub to: String,
    /// One value for each such span of the period; one for the whole when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granularity: Option<Granularity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Granularity {
    Day,
    Week,
    Month,
    Quarter,
    Year,
}

impl Granularity {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Granularity::Day => "day",
            Granularity::Week => "week",
            Granularity::Month => "month",
            Granularity::Quarter => "quarter",
            Granularity::Year => "year",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    /// The id of a dimension.
    pub dimension: String,
    pub operator: Operator,
    pub values: Vec<String>,
}

/// Named as the kernel names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Operator {
    /// One of the values.
    #[serde(rename = "equals")]
    Equals,
    /// None of the values.
    #[serde(rename = "notEquals")]
    NotEquals,
}

impl Operator {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Operator::Equals => "equals",
            Operator::NotEquals => "notEquals",
        }
    }
}

/// What the caller needs of the implementation that answers. Absent means
/// any.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Needs {
    /// Data at least this fresh.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freshness: Option<Freshness>,
    /// `exact` refuses an approximate implementation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exactness: Option<Exactness>,
}

impl Needs {
    fn is_empty(&self) -> bool {
        self.freshness.is_none() && self.exactness.is_none()
    }
}

/// Whether `text` is a day of the calendar, written `2026-01-31`.
fn day(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10
        || !bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
    {
        return false;
    }
    let number = |range: std::ops::Range<usize>| text[range].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// An id as assets have them.
fn id(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        && text.len() <= 64
}

impl MetricQuery {
    /// What can be said of the query without a release: every id is one,
    /// the period is days in order, nothing is asked twice.
    pub fn check(&self) -> Result<(), Refusal> {
        if !id(&self.metric) {
            return Err(Refusal::invalid("metric", "It is not an id"));
        }
        for (at, dimension) in self.dimensions.iter().enumerate() {
            let place = format!("dimensions[{at}]");
            if !id(dimension) {
                return Err(Refusal::invalid(&place, "It is not an id"));
            }
            if self.dimensions[..at].contains(dimension) {
                return Err(Refusal::invalid(
                    &place,
                    format!("`{dimension}` is asked twice"),
                ));
            }
        }
        if let Some(time) = &self.time {
            for (key, value) in [("from", &time.from), ("to", &time.to)] {
                if !day(value) {
                    return Err(Refusal::invalid(
                        &format!("time.{key}"),
                        "It is not a day, written as 2026-01-31",
                    ));
                }
            }
            if time.from > time.to {
                return Err(Refusal::invalid("time", "The period ends before it starts"));
            }
        }
        for (at, filter) in self.filters.iter().enumerate() {
            if !id(&filter.dimension) {
                return Err(Refusal::invalid(
                    &format!("filters[{at}].dimension"),
                    "It is not an id",
                ));
            }
            if filter.values.is_empty() {
                return Err(Refusal::invalid(
                    &format!("filters[{at}].values"),
                    "A filter needs a value",
                ));
            }
        }
        if let Some(implementation) = &self.implementation {
            if !id(implementation) {
                return Err(Refusal::invalid("implementation", "It is not an id"));
            }
        }
        if let Some(limit) = self.limit {
            if !(1..=MAX_LIMIT).contains(&limit) {
                return Err(Refusal::invalid(
                    "limit",
                    format!("It is not between 1 and {MAX_LIMIT}"),
                ));
            }
        }
        if self.timezone.as_deref().is_some_and(str::is_empty) {
            return Err(Refusal::invalid("timezone", "It is empty"));
        }
        Ok(())
    }
}

/// Reads a query written as JSON, and checks it.
pub fn parse(text: &str) -> Result<MetricQuery, Refusal> {
    let document: serde_json::Value = serde_json::from_str(text)
        .map_err(|_| Refusal::invalid("", "It is not a JSON document"))?;
    // A structure is written with its keys. Serde would also take a list of
    // its values in order, which no caller means.
    let object = |value: &serde_json::Value, at: &str| {
        if value.is_object() {
            Ok(())
        } else {
            Err(Refusal::invalid(at, "It is not an object with keys"))
        }
    };
    object(&document, "")?;
    for key in ["time", "needs"] {
        if let Some(value) = document.get(key).filter(|value| !value.is_null()) {
            object(value, key)?;
        }
    }
    if let Some(filters) = document.get("filters").and_then(|value| value.as_array()) {
        for (at, filter) in filters.iter().enumerate() {
            object(filter, &format!("filters[{at}]"))?;
        }
    }
    // Of a structure, serde says which key or which kind of value.
    let query: MetricQuery = serde_json::from_value(document)
        .map_err(|error| Refusal::invalid("", error.to_string()))?;
    query.check()?;
    Ok(query)
}
