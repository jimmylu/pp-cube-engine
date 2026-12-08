//! From a catalogue to the checks to run. Nothing here reaches an engine.

use std::collections::{BTreeMap, BTreeSet};

use pp_cube_model as cube;
use pp_semantic_model::{
    AssetKind, Baseline, BaselineRef, Catalogue, Coverage, DataType, Dataset, Exactness, Finding,
    Issue, Period, Relationship, Role, TechnicalMetric,
};
use pp_semantic_projection::{project, Implementation};
use serde::Serialize;
use serde_json::{json, Value};

/// The count of rows that every cube gets for the checks. It is added to a
/// copy of the projected model and is in no released model.
pub const ROWS: &str = "check__rows";

/// How close two values of an exact implementation have to be, as a
/// fraction: engines do not add the same numbers to the same last digit.
const EXACT: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckKind {
    DryRun,
    Grain,
    JoinKey,
    Baseline,
    Primary,
}

/// One Cube query, and the data source whose engine answers it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Question {
    pub data_source: String,
    pub query: Value,
}

/// What the answers have to be for a check to pass.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Expectation {
    /// The engine answers.
    Runs,
    /// No row: a row is a key that occurs more than once.
    NoRows,
    /// One value, within `tolerance` of `expected` as a fraction of it.
    Value { expected: f64, tolerance: f64 },
    /// Two answers by month, the primary's first, that agree month by month.
    Agree { tolerance: f64 },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    /// Stable for the same assets: the kind, the asset and what of it.
    pub id: String,
    pub kind: CheckKind,
    /// The asset the check is about, as its place: `datasets/claims`.
    pub asset: String,
    /// What is checked, in a sentence.
    pub about: String,
    /// The days the check reads; none when it reads all there is.
    pub period: Option<Period>,
    pub questions: Vec<Question>,
    pub expectation: Expectation,
    /// Why the check cannot be asked at all, when it cannot.
    pub not_planned: Option<String>,
}

/// The checks of a catalogue, and the model their questions are compiled on.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub model: cube::Model,
    pub checks: Vec<Check>,
}

fn date_range(period: &Period) -> Value {
    json!([period.from, period.to])
}

/// A count of rows by `fields` of a dataset, where it is more than one.
fn repeated(dataset: &Dataset, fields: &[&str], period: Option<&Period>) -> Value {
    let rows = format!("{}.{ROWS}", dataset.id);
    let mut query = json!({
        "measures": [rows],
        "dimensions": fields.iter().map(|field| format!("{}.{field}", dataset.id)).collect::<Vec<_>>(),
        "filters": [{ "member": rows, "operator": "gt", "values": ["1"] }],
        "limit": 1,
    });
    if let (Some(period), Some(time)) = (period, time_field(dataset)) {
        query["timeDimensions"] = json!([{
            "dimension": format!("{}.{time}", dataset.id),
            "dateRange": date_range(period),
        }]);
    }
    query
}

/// The field a dataset's rows are placed in time by: its first time field.
fn time_field(dataset: &Dataset) -> Option<&str> {
    dataset
        .fields
        .iter()
        .find(|field| field.data_type == DataType::Time)
        .map(|field| field.name.as_str())
}

/// Whether a row of a baseline lies within what an implementation covers.
fn covered(coverage: &Coverage, period: &Period, slice: &BTreeMap<String, String>) -> bool {
    // Days are written year, month, day, so text compares as time does.
    coverage
        .from
        .as_ref()
        .is_none_or(|from| *from <= period.from)
        && coverage.to.as_ref().is_none_or(|to| period.to <= *to)
        && slice.iter().all(|(dimension, value)| {
            coverage
                .scope
                .get(dimension)
                .is_none_or(|values| values.contains(value))
        })
}

fn later<'a>(a: &'a str, b: Option<&'a String>) -> &'a str {
    b.map_or(a, |b| if b.as_str() > a { b.as_str() } else { a })
}

fn earlier<'a>(a: &'a str, b: Option<&'a String>) -> &'a str {
    b.map_or(a, |b| if b.as_str() < a { b.as_str() } else { a })
}

struct Planner<'a> {
    catalogue: &'a Catalogue,
    period: &'a Period,
    /// Where each technical metric is found in the projected model.
    found: BTreeMap<&'a str, &'a Implementation>,
    checks: Vec<Check>,
}

impl Planner<'_> {
    fn dry_runs(&mut self) {
        for metric in self.catalogue.technical_metrics() {
            let Some(found) = self.found.get(metric.id.as_str()) else {
                continue;
            };
            self.checks.push(Check {
                id: format!("dry_run:technical-metrics/{}", metric.id),
                kind: CheckKind::DryRun,
                asset: format!("technical-metrics/{}", metric.id),
                about: format!("`{}` runs, by month", metric.id),
                period: Some(self.period.clone()),
                questions: vec![Question {
                    data_source: found.data_source.clone(),
                    query: json!({
                        "measures": [found.member],
                        "timeDimensions": [{
                            "dimension": found.time,
                            "granularity": "month",
                            "dateRange": date_range(self.period),
                        }],
                        "limit": 1,
                    }),
                }],
                expectation: Expectation::Runs,
                not_planned: None,
            });
        }
    }

    fn keys(&mut self) {
        // The same key of the same dataset over the same days is asked once.
        let mut asked: BTreeSet<(String, Vec<String>, bool)> = BTreeSet::new();
        let mut key = |dataset: &Dataset, fields: &[&str], timed: bool| {
            let mut sorted: Vec<String> = fields.iter().map(|field| (*field).to_owned()).collect();
            sorted.sort();
            asked.insert((dataset.id.clone(), sorted, timed))
        };
        for dataset in self.catalogue.datasets() {
            let grain: Vec<&str> = dataset.grain.iter().map(String::as_str).collect();
            let timed = time_field(dataset).is_some();
            if key(dataset, &grain, timed) {
                self.checks.push(Check {
                    id: format!("grain:datasets/{}", dataset.id),
                    kind: CheckKind::Grain,
                    asset: format!("datasets/{}", dataset.id),
                    about: format!(
                        "({}) identifies one row of `{}`",
                        grain.join(", "),
                        dataset.id
                    ),
                    period: timed.then(|| self.period.clone()),
                    questions: vec![Question {
                        data_source: dataset.data_source.clone(),
                        query: repeated(dataset, &grain, Some(self.period)),
                    }],
                    expectation: Expectation::NoRows,
                    not_planned: None,
                });
            }
        }
        for dataset in self.catalogue.datasets() {
            for join in &dataset.joins {
                // The second tier holds that the target exists.
                let Some(target) = self.catalogue.dataset(&join.to) else {
                    continue;
                };
                let there: Vec<&str> = join.on.iter().map(|key| key.to_field.as_str()).collect();
                let here: Vec<&str> = join.on.iter().map(|key| key.field.as_str()).collect();
                // The key is asked on the side that has to be unique: a row
                // there meets one row here for a many-to-one join, both for a
                // one-to-one join, and a row here meets many rows there for a
                // one-to-many join, which asks this dataset alone. The whole
                // of the side is read, whenever its rows were written.
                let sides = match join.relationship {
                    Relationship::ManyToOne => vec![(target, there, "")],
                    Relationship::OneToOne => {
                        vec![(target, there, ""), (dataset, here, ":source")]
                    }
                    Relationship::OneToMany => vec![(dataset, here, ":source")],
                };
                for (side, fields, suffix) in sides {
                    if !key(side, &fields, false) {
                        continue;
                    }
                    self.checks.push(Check {
                        id: format!("join_key:datasets/{}->{}{suffix}", dataset.id, join.to),
                        kind: CheckKind::JoinKey,
                        asset: format!("datasets/{}", dataset.id),
                        about: format!(
                            "the join of `{}` to `{}` meets one row: ({}) identifies one row of `{}`",
                            dataset.id,
                            join.to,
                            fields.join(", "),
                            side.id
                        ),
                        period: None,
                        questions: vec![Question {
                            data_source: side.data_source.clone(),
                            query: repeated(side, &fields, None),
                        }],
                        expectation: Expectation::NoRows,
                        not_planned: None,
                    });
                }
            }
        }
    }

    fn baselines(&mut self) {
        for metric in self.catalogue.technical_metrics() {
            let (Some(reference), Some(found)) =
                (&metric.baseline, self.found.get(metric.id.as_str()))
            else {
                continue;
            };
            if metric.profile.role == Role::Deprecated {
                continue;
            }
            // The second tier holds that the baseline exists.
            let Some(baseline) = self.catalogue.baseline(&reference.source) else {
                continue;
            };
            self.baseline_rows(metric, reference, baseline, found);
        }
    }

    fn baseline_rows(
        &mut self,
        metric: &TechnicalMetric,
        reference: &BaselineRef,
        baseline: &Baseline,
        found: &Implementation,
    ) {
        for (index, row) in baseline.rows.iter().enumerate() {
            // A row outside what the implementation covers is not its to match.
            if !covered(&metric.coverage, &row.period, &row.slice) {
                continue;
            }
            let filters: Option<Vec<Value>> = row
                .slice
                .iter()
                .map(|(dimension, value)| {
                    let member = found.dimensions.get(dimension)?;
                    Some(json!({ "member": member, "operator": "equals", "values": [value] }))
                })
                .collect();
            let slice: Vec<String> = row
                .slice
                .iter()
                .map(|(dimension, value)| format!("{dimension} = {value}"))
                .collect();
            let about = format!(
                "`{}` from {} to {}{} is {}, as `{}` says",
                metric.id,
                row.period.from,
                row.period.to,
                if slice.is_empty() {
                    String::new()
                } else {
                    format!(", {}", slice.join(", "))
                },
                row.value,
                baseline.id
            );
            let mut query = json!({
                "measures": [found.member],
                "timeDimensions": [{ "dimension": found.time, "dateRange": date_range(&row.period) }],
            });
            if let Some(filters) = &filters {
                if !filters.is_empty() {
                    query["filters"] = json!(filters);
                }
            }
            self.checks.push(Check {
                id: format!("baseline:technical-metrics/{}:{}", metric.id, index + 1),
                kind: CheckKind::Baseline,
                asset: format!("technical-metrics/{}", metric.id),
                about,
                period: Some(row.period.clone()),
                questions: vec![Question {
                    data_source: found.data_source.clone(),
                    query,
                }],
                expectation: Expectation::Value {
                    expected: row.value,
                    tolerance: reference.tolerance,
                },
                // The second tier holds that the view has the dimensions.
                not_planned: filters
                    .is_none()
                    .then(|| "the view has no field for a dimension of the slice".to_owned()),
            });
        }
    }

    fn primaries(&mut self) {
        for metric in self.catalogue.technical_metrics() {
            if metric.profile.role != Role::Alternative {
                continue;
            }
            let Some(primary) = self.catalogue.primary(&metric.implements.metric) else {
                continue;
            };
            let (Some(own), Some(theirs)) = (
                self.found.get(metric.id.as_str()),
                self.found.get(primary.id.as_str()),
            ) else {
                continue;
            };
            // The days both have data for, within those asked about.
            let from = later(
                later(&self.period.from, primary.coverage.from.as_ref()),
                metric.coverage.from.as_ref(),
            );
            let to = earlier(
                earlier(&self.period.to, primary.coverage.to.as_ref()),
                metric.coverage.to.as_ref(),
            );
            let common = Period {
                from: from.to_owned(),
                to: to.to_owned(),
            };
            let mut not_planned = (from > to).then(|| {
                "the two have no day in common within the period that was asked about".to_owned()
            });
            // The values both have data for: of each dimension either names.
            let mut scope: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
            for (dimension, values) in primary.coverage.scope.iter().chain(&metric.coverage.scope) {
                let both = scope
                    .entry(dimension)
                    .or_insert_with(|| values.iter().collect());
                both.retain(|value| values.contains(value));
            }
            let filters_of = |found: &Implementation| -> Option<Vec<Value>> {
                scope
                    .iter()
                    .map(|(dimension, values)| {
                        let member = found.dimensions.get(*dimension)?;
                        Some(json!({ "member": member, "operator": "equals", "values": values }))
                    })
                    .collect()
            };
            if scope.values().any(Vec::is_empty) {
                not_planned.get_or_insert_with(|| {
                    "the two cover no value of a dimension in common".to_owned()
                });
            }
            let question = |found: &Implementation| -> Option<Question> {
                let mut query = json!({
                    "measures": [found.member],
                    "timeDimensions": [{
                        "dimension": found.time,
                        "granularity": "month",
                        "dateRange": date_range(&common),
                    }],
                });
                let filters = filters_of(found)?;
                if !filters.is_empty() {
                    query["filters"] = json!(filters);
                }
                Some(Question {
                    data_source: found.data_source.clone(),
                    query,
                })
            };
            let questions: Vec<Question> = [question(theirs), question(own)]
                .into_iter()
                .flatten()
                .collect();
            if questions.len() < 2 {
                not_planned.get_or_insert_with(|| {
                    "one of the two views has no field for a dimension of the coverage".to_owned()
                });
            }
            let tolerance = match metric.profile.exactness {
                Exactness::Approximate => metric.profile.tolerance.unwrap_or(EXACT),
                Exactness::Exact => EXACT,
            };
            self.checks.push(Check {
                id: format!("primary:technical-metrics/{}", metric.id),
                kind: CheckKind::Primary,
                asset: format!("technical-metrics/{}", metric.id),
                about: format!(
                    "`{}` returns what the primary `{}` returns, month by month",
                    metric.id, primary.id
                ),
                period: Some(common),
                questions,
                expectation: Expectation::Agree { tolerance },
                not_planned,
            });
        }
    }
}

/// The checks of `catalogue` for the days of `period`. A catalogue that
/// cannot be projected has none: what stops the projection is returned.
pub fn plan(catalogue: &Catalogue, period: &Period) -> Result<Plan, Vec<Finding>> {
    let projection = project(catalogue)?;
    let mut model = projection.model;
    let mut taken = Vec::new();
    for cube in &mut model.cubes {
        if cube.measures.iter().any(|measure| measure.name == ROWS)
            || cube
                .dimensions
                .iter()
                .any(|dimension| dimension.name == ROWS)
        {
            taken.push(Finding {
                kind: AssetKind::Dataset,
                id: cube.name.clone(),
                issue: Issue {
                    path: String::new(),
                    rule: "name_taken".to_owned(),
                    message: format!("`{ROWS}` is the name the checks count rows under"),
                },
            });
            continue;
        }
        // A count of rows; the kernel's own type reads it from its document.
        if let Ok(rows) = serde_json::from_value(json!({ "name": ROWS, "type": "count" })) {
            cube.measures.push(rows);
        }
    }
    if !taken.is_empty() {
        return Err(taken);
    }
    let found = projection
        .bindings
        .metrics
        .values()
        .flat_map(|metric| &metric.implementations)
        .map(|implementation| (implementation.technical_metric.as_str(), implementation))
        .collect();
    let mut planner = Planner {
        catalogue,
        period,
        found,
        checks: Vec::new(),
    };
    planner.dry_runs();
    planner.keys();
    planner.baselines();
    planner.primaries();
    Ok(Plan {
        model,
        checks: planner.checks,
    })
}
