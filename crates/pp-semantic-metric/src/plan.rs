//! From a query and the binding file of a release to the implementation
//! that answers and the Cube query on its view.

use std::collections::BTreeSet;

use pp_semantic_model::{DimensionKind, Exactness, Freshness, Role};
use pp_semantic_projection::{Bindings, Implementation};
use serde::Serialize;
use serde_json::{json, Value};

use crate::query::{MetricQuery, Operator};
use crate::refusal::{Considered, Outcome, Reason, Refusal, RefusalCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    Dimension,
    /// The start of a span of the period, when the query has a granularity.
    Time,
    Metric,
}

/// One member the Cube query asks for, and what it is to the caller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Column {
    pub member: String,
    pub kind: ColumnKind,
    /// The id of the dimension or of the business metric.
    pub id: String,
}

/// How a query is answered.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Plan {
    /// The business metric, as the release has it.
    pub metric: String,
    pub metric_version: u32,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<u8>,
    /// The implementation that answers, as the binding file describes it.
    pub implementation: Implementation,
    /// Every implementation of the metric in the order they are tried, with
    /// why each was or was not taken.
    pub considered: Vec<Considered>,
    /// The Cube query for the kernel, on the model of the same release.
    pub query: Value,
    /// The time zone to compile with.
    pub timezone: String,
    /// The members asked for, in the order of the query: dimensions, time,
    /// the metric.
    pub columns: Vec<Column>,
}

/// Smaller is fresher.
fn staleness(freshness: Freshness) -> u8 {
    match freshness {
        Freshness::Realtime => 0,
        Freshness::Intraday => 1,
        Freshness::Daily => 2,
    }
}

/// Why `implementation` cannot answer `query`; nothing when it can.
fn reasons(
    implementation: &Implementation,
    query: &MetricQuery,
    used: &BTreeSet<&str>,
) -> Vec<Reason> {
    let mut reasons = Vec::new();
    if implementation.role == Role::Deprecated {
        reasons.push(Reason::Deprecated);
    }
    if query
        .implementation
        .as_deref()
        .is_some_and(|named| named != implementation.technical_metric)
    {
        reasons.push(Reason::NotRequested);
    }
    for dimension in used {
        if !implementation.dimensions.contains_key(*dimension) {
            reasons.push(Reason::DimensionNotSupported {
                dimension: (*dimension).to_owned(),
            });
        }
    }
    let bounded = implementation.from.is_some() || implementation.to.is_some();
    match &query.time {
        None if implementation.time_required => reasons.push(Reason::PeriodRequired),
        // Without a period the answer would be of the covered days and
        // pass for one of all time.
        None if bounded => reasons.push(Reason::CoverageNeedsPeriod),
        None => {}
        Some(time) => {
            // Days written alike compare as text.
            let before = implementation
                .from
                .as_ref()
                .is_some_and(|from| &time.from < from);
            let after = implementation.to.as_ref().is_some_and(|to| &time.to > to);
            if before || after {
                reasons.push(Reason::PeriodNotCovered {
                    from: implementation.from.clone(),
                    to: implementation.to.clone(),
                });
            }
        }
    }
    for (dimension, covered) in &implementation.scope {
        let held = query.filters.iter().any(|filter| {
            &filter.dimension == dimension
                && filter.operator == Operator::Equals
                && filter.values.iter().all(|value| covered.contains(value))
        });
        if !held {
            reasons.push(Reason::ScopeNotCovered {
                dimension: dimension.clone(),
                values: covered.clone(),
            });
        }
    }
    if query.needs.exactness == Some(Exactness::Exact)
        && implementation.exactness != Exactness::Exact
    {
        reasons.push(Reason::NotExact);
    }
    if query
        .needs
        .freshness
        .is_some_and(|needed| staleness(implementation.freshness) > staleness(needed))
    {
        reasons.push(Reason::NotFreshEnough {
            freshness: implementation.freshness,
        });
    }
    reasons
}

/// The Cube query on the view of `implementation`, and what each member it
/// asks for is to the caller.
fn written(implementation: &Implementation, query: &MetricQuery) -> (Value, Vec<Column>) {
    let member = |dimension: &str| implementation.dimensions[dimension].clone();
    let mut columns: Vec<Column> = query
        .dimensions
        .iter()
        .map(|dimension| Column {
            member: member(dimension),
            kind: ColumnKind::Dimension,
            id: dimension.clone(),
        })
        .collect();
    let mut cube = json!({
        "measures": [implementation.member],
    });
    if !query.dimensions.is_empty() {
        cube["dimensions"] = query.dimensions.iter().map(|one| member(one)).collect();
    }
    if let Some(time) = &query.time {
        let mut by_time = json!({
            "dimension": implementation.time,
            "dateRange": [time.from, time.to],
        });
        if let Some(granularity) = time.granularity {
            by_time["granularity"] = granularity.name().into();
            // The dimension the time member stands for, where it stands for one.
            let id = implementation
                .dimensions
                .iter()
                .find(|(_, member)| **member == implementation.time)
                .map_or("time", |(id, _)| id.as_str());
            columns.push(Column {
                member: implementation.time.clone(),
                kind: ColumnKind::Time,
                id: id.to_owned(),
            });
        }
        cube["timeDimensions"] = json!([by_time]);
    }
    if !query.filters.is_empty() {
        cube["filters"] = query
            .filters
            .iter()
            .map(|filter| {
                json!({
                    "member": member(&filter.dimension),
                    "operator": filter.operator.name(),
                    "values": filter.values,
                })
            })
            .collect();
    }
    // The rows come in one order whatever the engine: by time, then by the
    // dimensions as asked.
    let order: Vec<Value> = columns
        .iter()
        .filter(|column| column.kind == ColumnKind::Time)
        .chain(
            columns
                .iter()
                .filter(|column| column.kind == ColumnKind::Dimension),
        )
        .map(|column| json!([column.member, "asc"]))
        .collect();
    if !order.is_empty() {
        cube["order"] = order.into();
    }
    if let Some(limit) = query.limit {
        cube["limit"] = limit.into();
    }
    columns.push(Column {
        member: implementation.member.clone(),
        kind: ColumnKind::Metric,
        id: query.metric.clone(),
    });
    (cube, columns)
}

/// Plans `query` on the binding file of a release: the first implementation
/// of the metric, larger priority first, that can answer it.
pub fn plan(bindings: &Bindings, query: &MetricQuery) -> Result<Plan, Refusal> {
    query.check()?;
    let Some(metric) = bindings.metrics.get(&query.metric) else {
        return Err(Refusal::new(
            RefusalCode::UnknownMetric,
            "metric",
            format!("The release has no business metric `{}`", query.metric),
        ));
    };

    // What the query uses, each with its first place in it.
    let grouped = query
        .dimensions
        .iter()
        .enumerate()
        .map(|(at, dimension)| (dimension, format!("dimensions[{at}]")));
    let filtered = query
        .filters
        .iter()
        .enumerate()
        .map(|(at, filter)| (&filter.dimension, format!("filters[{at}].dimension")));
    let mut used = BTreeSet::new();
    for (dimension, place) in grouped.chain(filtered) {
        match bindings.dimensions.get(dimension) {
            None => {
                return Err(Refusal::new(
                    RefusalCode::UnknownDimension,
                    &place,
                    format!("No metric of the release can be asked by `{dimension}`"),
                ))
            }
            Some(known) if known.kind == DimensionKind::Time => {
                return Err(Refusal::new(
                    RefusalCode::TimeDimension,
                    &place,
                    format!(
                        "`{dimension}` is a time dimension; a metric is asked over time by `time`, with a period and a granularity"
                    ),
                ))
            }
            Some(_) => {
                used.insert(dimension.as_str());
            }
        }
    }
    if let Some(named) = &query.implementation {
        if !metric
            .implementations
            .iter()
            .any(|one| &one.technical_metric == named)
        {
            return Err(Refusal::new(
                RefusalCode::UnknownImplementation,
                "implementation",
                format!("`{}` has no implementation `{named}`", query.metric),
            ));
        }
    }

    let mut chosen = None;
    let considered: Vec<Considered> = metric
        .implementations
        .iter()
        .map(|implementation| {
            let reasons = reasons(implementation, query, &used);
            let outcome = match (reasons.is_empty(), chosen.is_some()) {
                (false, _) => Outcome::DoesNotFit,
                (true, true) => Outcome::Fits,
                (true, false) => {
                    chosen = Some(implementation);
                    Outcome::Chosen
                }
            };
            Considered {
                technical_metric: implementation.technical_metric.clone(),
                version: implementation.version,
                role: implementation.role,
                priority: implementation.priority,
                outcome,
                reasons,
            }
        })
        .collect();
    let Some(implementation) = chosen else {
        return Err(Refusal {
            code: RefusalCode::NoImplementation,
            message: format!(
                "No implementation of `{}` can answer the query",
                query.metric
            ),
            at: None,
            considered,
        });
    };

    let (cube, columns) = written(implementation, query);
    Ok(Plan {
        metric: query.metric.clone(),
        metric_version: metric.version,
        name: metric.name.clone(),
        unit: metric.unit.clone(),
        precision: metric.precision,
        implementation: implementation.clone(),
        considered,
        query: cube,
        timezone: query.timezone.clone().unwrap_or_else(|| "UTC".to_owned()),
        columns,
    })
}
