//! From a catalogue to a Cube model.
//!
//! A dataset becomes a cube that is not public; a view becomes a view; a
//! technical metric becomes one measure the view takes in, with helper
//! measures beside it where an input is filtered or shifted in time. A helper
//! is in no view, so no caller can ask for it.

use std::collections::{BTreeMap, BTreeSet};

use pp_cube_model as cube;
use pp_cube_model::validate_model;
use pp_semantic_model::{
    Aggregation, AnalysisView, AssetKind, Calculation, Catalogue, DataType, Dataset, DatasetField,
    Duration, Expr, FieldFilter, Finding, Input, Issue, Operation, Relationship, TechnicalMetric,
    TimeUnit, ViewMembers, Window,
};
use serde_json::json;

use crate::bindings::{Bindings, DimensionBinding, Implementation, MetricBinding};
use crate::condition::condition;

/// What a release carries beside the definitions themselves.
#[derive(Debug, Clone, PartialEq)]
pub struct Projection {
    /// The Cube model the kernel compiles.
    pub model: cube::Model,
    pub bindings: Bindings,
}

fn refusal(
    kind: AssetKind,
    id: &str,
    path: impl Into<String>,
    rule: &str,
    message: impl Into<String>,
) -> Finding {
    Finding {
        kind,
        id: id.to_owned(),
        issue: Issue {
            path: path.into(),
            rule: rule.to_owned(),
            message: message.into(),
        },
    }
}

/// The SQL of a field inside its own cube.
fn field_sql(field: &DatasetField) -> String {
    field
        .expr
        .clone()
        .unwrap_or_else(|| format!("{{CUBE}}.{}", field.name))
}

/// A reference to `member` of `cube`, written inside the cube `from`.
fn reference(from: &str, cube: &str, member: &str) -> String {
    if from == cube {
        format!("{{{member}}}")
    } else {
        format!("{{{cube}.{member}}}")
    }
}

fn unit(unit: TimeUnit) -> &'static str {
    match unit {
        TimeUnit::Day => "day",
        TimeUnit::Week => "week",
        TimeUnit::Month => "month",
        TimeUnit::Quarter => "quarter",
        TimeUnit::Year => "year",
    }
}

fn interval(duration: Duration) -> String {
    format!("{} {}", duration.count, unit(duration.unit))
}

fn dimension_type(data_type: DataType) -> cube::DimensionType {
    match data_type {
        DataType::String => cube::DimensionType::String,
        DataType::Number => cube::DimensionType::Number,
        DataType::Boolean => cube::DimensionType::Boolean,
        DataType::Time => cube::DimensionType::Time,
    }
}

fn measure(name: &str, measure_type: cube::MeasureType, sql: Option<String>) -> cube::Measure {
    cube::Measure {
        name: name.to_owned(),
        measure_type,
        sql,
        filters: Vec::new(),
        title: None,
        description: None,
        public: None,
        meta: None,
        format: None,
        rolling_window: None,
        multi_stage: None,
        time_shift: Vec::new(),
    }
}

/// The conditions of `filters` on fields of `dataset`, each as SQL: inside a
/// measure of its cube when `qualified`, or over the bare columns of its
/// table when not.
fn field_conditions(
    dataset: &Dataset,
    filters: &[FieldFilter],
    path: &str,
    qualified: bool,
    refused: &mut Vec<Finding>,
) -> Vec<String> {
    let mut conditions = Vec::new();
    for (index, filter) in filters.iter().enumerate() {
        let at = format!("{path}/{index}");
        // The first tier holds that the field is one of the dataset's.
        let Some(field) = dataset
            .fields
            .iter()
            .find(|field| field.name == filter.field)
        else {
            continue;
        };
        let column = match (qualified, &field.expr) {
            (true, _) => field_sql(field),
            (false, None) => field.name.clone(),
            (false, Some(_)) => {
                refused.push(refusal(
                    AssetKind::Dataset,
                    &dataset.id,
                    at,
                    "not_projectable",
                    format!(
                        "`{}` is an expression; a mandatory filter is projected on a plain column",
                        field.name
                    ),
                ));
                continue;
            }
        };
        match condition(&column, field.data_type, filter.operator, &filter.values) {
            Ok(sql) => conditions.push(sql),
            Err(reason) => refused.push(refusal(
                AssetKind::Dataset,
                &dataset.id,
                at,
                "not_projectable",
                reason,
            )),
        }
    }
    conditions
}

fn dataset_cube(dataset: &Dataset, refused: &mut Vec<Finding>) -> cube::Cube {
    let mandatory = field_conditions(
        dataset,
        &dataset.mandatory_filters,
        "/mandatory_filters",
        false,
        refused,
    );
    // A mandatory filter is part of what the cube selects from, so no query
    // on the cube, whatever asks it, reads a row the filter excludes.
    let (sql_table, sql) = if mandatory.is_empty() {
        (Some(dataset.table.clone()), None)
    } else {
        (
            None,
            Some(format!(
                "SELECT * FROM {} WHERE {}",
                dataset.table,
                mandatory.join(" AND ")
            )),
        )
    };
    let dimensions = dataset
        .fields
        .iter()
        .map(|field| cube::Dimension {
            name: field.name.clone(),
            sql: field_sql(field),
            dimension_type: dimension_type(field.data_type),
            primary_key: dataset.grain.contains(&field.name),
            title: None,
            description: field.description.clone(),
            public: None,
            meta: None,
            granularities: Vec::new(),
        })
        .collect();
    let mut measures = Vec::new();
    for (index, declared) in dataset.measures.iter().enumerate() {
        let measure_type = match declared.agg {
            Aggregation::Sum => cube::MeasureType::Sum,
            Aggregation::Count => cube::MeasureType::Count,
            Aggregation::CountDistinct => cube::MeasureType::CountDistinct,
            Aggregation::CountDistinctApprox => cube::MeasureType::CountDistinctApprox,
            Aggregation::Min => cube::MeasureType::Min,
            Aggregation::Max => cube::MeasureType::Max,
            Aggregation::Avg => cube::MeasureType::Avg,
        };
        let sql = declared.expr.as_ref().and_then(|expr| {
            dataset
                .fields
                .iter()
                .find(|field| &field.name == expr)
                .map(field_sql)
        });
        let mut projected = measure(&declared.name, measure_type, sql);
        projected.description.clone_from(&declared.description);
        projected.filters = field_conditions(
            dataset,
            &declared.filters,
            &format!("/measures/{index}/filters"),
            true,
            refused,
        )
        .into_iter()
        .map(|sql| cube::MeasureFilter { sql })
        .collect();
        measures.push(projected);
    }
    let joins = dataset
        .joins
        .iter()
        .map(|join| cube::Join {
            name: join.to.clone(),
            relationship: match join.relationship {
                Relationship::ManyToOne => cube::Relationship::ManyToOne,
                Relationship::OneToOne => cube::Relationship::OneToOne,
                Relationship::OneToMany => cube::Relationship::OneToMany,
            },
            sql: join
                .on
                .iter()
                .map(|key| {
                    let here = dataset.fields.iter().find(|field| field.name == key.field);
                    format!(
                        "{} = {{{}.{}}}",
                        here.map_or_else(|| format!("{{CUBE}}.{}", key.field), field_sql),
                        join.to,
                        key.to_field
                    )
                })
                .collect::<Vec<_>>()
                .join(" AND "),
        })
        .collect();
    cube::Cube {
        name: dataset.id.clone(),
        sql_table,
        sql,
        data_source: dataset.data_source.clone(),
        sql_alias: None,
        title: None,
        description: dataset.description.clone(),
        public: Some(false),
        meta: None,
        joins,
        dimensions,
        measures,
        segments: Vec::new(),
    }
}

/// Where something a technical metric computes on is found.
#[derive(Clone)]
struct Operand {
    /// The path of the view that reaches its cube.
    path: String,
    cube: String,
    name: String,
    /// Its definition when it is an aggregate, which can take a further
    /// filter or a window; absent when it is calculated from others.
    aggregate: Option<cube::Measure>,
    multi_stage: bool,
}

struct Projector<'a> {
    catalogue: &'a Catalogue,
    cubes: BTreeMap<String, cube::Cube>,
    /// Where each technical metric already projected is found.
    placed: BTreeMap<String, Operand>,
    /// For a view and a path of it, the measures of technical metrics it takes in.
    taken: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    refused: Vec<Finding>,
}

impl Projector<'_> {
    fn add(
        &mut self,
        metric: &TechnicalMetric,
        cube: &str,
        measure: cube::Measure,
    ) -> Result<(), Finding> {
        let Some(target) = self.cubes.get_mut(cube) else {
            return Ok(());
        };
        if target
            .measures
            .iter()
            .any(|existing| existing.name == measure.name)
            || target
                .dimensions
                .iter()
                .any(|existing| existing.name == measure.name)
        {
            return Err(refusal(
                AssetKind::TechnicalMetric,
                &metric.id,
                "/id",
                "name_taken",
                format!(
                    "The dataset `{cube}` already has a member named `{}`, which this metric would generate",
                    measure.name
                ),
            ));
        }
        target.measures.push(measure);
        Ok(())
    }

    fn resolve(&self, name: &str, members: &ViewMembers<'_>) -> Option<Operand> {
        if let Some(found) = members.measures.get(name) {
            let aggregate = self
                .cubes
                .get(&found.dataset.id)
                .and_then(|cube| cube.measures.iter().find(|measure| measure.name == name))
                .cloned();
            return Some(Operand {
                path: found.path.to_owned(),
                cube: found.dataset.id.clone(),
                name: name.to_owned(),
                aggregate,
                multi_stage: false,
            });
        }
        self.placed.get(name).cloned()
    }

    /// The operand an input stands for, after its filter and its shift.
    /// `filtered` and `shifted` are the names the measures generated for the
    /// two steps get.
    #[allow(clippy::too_many_arguments)]
    fn prepare(
        &mut self,
        metric: &TechnicalMetric,
        members: &ViewMembers<'_>,
        input: &Input,
        at: &str,
        filtered: &str,
        shifted: &str,
    ) -> Result<Option<Operand>, Finding> {
        let no = |path: String, message: String| {
            refusal(
                AssetKind::TechnicalMetric,
                &metric.id,
                path,
                "not_projectable",
                message,
            )
        };
        // An input that is a technical metric refused before is not reported again.
        let Some(mut operand) = self.resolve(&input.name, members) else {
            return Ok(None);
        };
        if !input.filter.is_empty() {
            let Some(mut copy) = operand.aggregate.clone() else {
                return Err(no(
                    format!("{at}/filter"),
                    format!(
                        "`{}` is calculated from other measures; a filter is projected on an aggregate only",
                        input.name
                    ),
                ));
            };
            for (index, filter) in input.filter.iter().enumerate() {
                let at = format!("{at}/filter/{index}");
                // The second tier holds that the member is a field of the view.
                let Some(member) = members.fields.get(filter.member.as_str()) else {
                    continue;
                };
                let column = if member.dataset.id == operand.cube {
                    field_sql(member.field)
                } else if member.path.starts_with(&format!("{}.", operand.path)) {
                    reference(&operand.cube, &member.dataset.id, &member.field.name)
                } else {
                    return Err(no(
                        at,
                        format!(
                            "`{}` is in `{}`, which the dataset of `{}`, `{}`, does not reach",
                            filter.member, member.dataset.id, input.name, operand.cube
                        ),
                    ));
                };
                let sql = condition(
                    &column,
                    member.field.data_type,
                    filter.operator,
                    &filter.values,
                )
                .map_err(|reason| no(at, reason))?;
                copy.filters.push(cube::MeasureFilter { sql });
            }
            copy.name = filtered.to_owned();
            copy.description = None;
            copy.meta = None;
            self.add(metric, &operand.cube, copy.clone())?;
            operand.name = filtered.to_owned();
            operand.aggregate = Some(copy);
        }
        if let Some(offset) = input.offset_window {
            let Some(time) = members.fields.get(metric.agg_time_dimension.as_str()) else {
                return Ok(None);
            };
            if operand.path != time.path && !operand.path.starts_with(&format!("{}.", time.path)) {
                return Err(no(
                    format!("{at}/offset_window"),
                    format!(
                        "The time member `{}` is in `{}`, which does not reach the dataset of `{}`, `{}`",
                        metric.agg_time_dimension, time.dataset.id, input.name, operand.cube
                    ),
                ));
            }
            let mut shift = measure(
                shifted,
                cube::MeasureType::Number,
                Some(reference(&time.dataset.id, &operand.cube, &operand.name)),
            );
            shift.multi_stage = Some(true);
            shift.time_shift = vec![cube::TimeShift {
                time_dimension: Some(time.field.name.clone()),
                interval: interval(offset),
                shift_type: "prior".to_owned(),
            }];
            self.add(metric, &time.dataset.id, shift)?;
            operand = Operand {
                path: time.path.to_owned(),
                cube: time.dataset.id.clone(),
                name: shifted.to_owned(),
                aggregate: None,
                multi_stage: true,
            };
        }
        Ok(Some(operand))
    }

    /// One technical metric as a measure named by its id. `Ok(None)` when it
    /// is built on a metric that was refused.
    fn place(
        &mut self,
        metric: &TechnicalMetric,
        view: &AnalysisView,
        members: &ViewMembers<'_>,
    ) -> Result<Option<Operand>, Finding> {
        let id = metric.id.as_str();
        let helper = |alias: &str, step: &str| format!("{id}__{alias}_{step}");
        let root = Operand {
            path: view.root.clone(),
            cube: view.root.clone(),
            name: id.to_owned(),
            aggregate: None,
            multi_stage: false,
        };
        match &metric.calculation {
            Calculation::Simple { input } => {
                let plain = input.filter.is_empty() && input.offset_window.is_none();
                let (filtered, shifted) = if input.offset_window.is_some() {
                    (format!("{id}__filtered"), id.to_owned())
                } else {
                    (id.to_owned(), id.to_owned())
                };
                let Some(operand) =
                    self.prepare(metric, members, input, "/input", &filtered, &shifted)?
                else {
                    return Ok(None);
                };
                if !plain {
                    return Ok(Some(operand));
                }
                // The measure itself under the metric's name: a copy of an
                // aggregate, or a reference to what is calculated.
                let copy = match &operand.aggregate {
                    Some(aggregate) => cube::Measure {
                        name: id.to_owned(),
                        description: None,
                        meta: None,
                        ..aggregate.clone()
                    },
                    None => {
                        let mut wrapper = measure(
                            id,
                            cube::MeasureType::Number,
                            Some(reference(&operand.cube, &operand.cube, &operand.name)),
                        );
                        wrapper.multi_stage = operand.multi_stage.then_some(true);
                        wrapper
                    }
                };
                self.add(metric, &operand.cube, copy.clone())?;
                Ok(Some(Operand {
                    name: id.to_owned(),
                    aggregate: operand.aggregate.is_some().then_some(copy),
                    ..operand
                }))
            }
            Calculation::Cumulative { input, window } => {
                let Some(operand) = self.resolve(&input.name, members) else {
                    return Ok(None);
                };
                let Some(aggregate) = operand.aggregate.clone() else {
                    return Err(refusal(
                        AssetKind::TechnicalMetric,
                        id,
                        "/input",
                        "not_projectable",
                        format!(
                            "`{}` is calculated from other measures; a window is projected on an aggregate only",
                            input.name
                        ),
                    ));
                };
                let operand = if input.filter.is_empty() {
                    self.add(
                        metric,
                        &operand.cube,
                        cube::Measure {
                            name: id.to_owned(),
                            description: None,
                            meta: None,
                            ..aggregate
                        },
                    )?;
                    operand
                } else {
                    match self.prepare(metric, members, input, "/input", id, id)? {
                        Some(operand) => operand,
                        None => return Ok(None),
                    }
                };
                let rolling = match window {
                    Some(Window::Trailing(length)) => cube::RollingWindow {
                        trailing: Some(interval(*length)),
                        leading: None,
                        offset: None,
                        window_type: None,
                        granularity: None,
                    },
                    Some(Window::ToDate(grain)) => cube::RollingWindow {
                        trailing: None,
                        leading: None,
                        offset: None,
                        window_type: Some("to_date".to_owned()),
                        granularity: Some(unit(*grain).to_owned()),
                    },
                    // The first tier holds that a cumulative metric has one.
                    None => return Ok(None),
                };
                if let Some(generated) = self
                    .cubes
                    .get_mut(&operand.cube)
                    .and_then(|cube| cube.measures.iter_mut().find(|measure| measure.name == id))
                {
                    generated.rolling_window = Some(rolling);
                }
                Ok(Some(Operand {
                    name: id.to_owned(),
                    // What is accumulated is not filtered or accumulated again.
                    aggregate: None,
                    ..operand
                }))
            }
            Calculation::Ratio {
                numerator,
                denominator,
            } => {
                let mut operands = Vec::new();
                for (input, at, alias) in [
                    (numerator, "/numerator", "numerator"),
                    (denominator, "/denominator", "denominator"),
                ] {
                    let alias = input.alias.as_deref().unwrap_or(alias);
                    match self.prepare(
                        metric,
                        members,
                        input,
                        at,
                        &helper(alias, "filtered"),
                        &helper(alias, "shifted"),
                    )? {
                        Some(operand) => operands.push(operand),
                        None => return Ok(None),
                    }
                }
                // The first tier holds that only the numerator may count as zero.
                let above = reference(&root.cube, &operands[0].cube, &operands[0].name);
                let mut ratio = measure(
                    id,
                    cube::MeasureType::Number,
                    Some(format!(
                        "{} / NULLIF({}, 0)",
                        if numerator.fills_nulls {
                            or_zero(&above)
                        } else {
                            above
                        },
                        reference(&root.cube, &operands[1].cube, &operands[1].name)
                    )),
                );
                let multi_stage = operands.iter().any(|operand| operand.multi_stage);
                ratio.multi_stage = multi_stage.then_some(true);
                self.add(metric, &root.cube, ratio)?;
                Ok(Some(Operand {
                    multi_stage,
                    ..root
                }))
            }
            Calculation::Derived { parsed, inputs, .. } => {
                // The first tier holds that the expression parses.
                let Some(parsed) = parsed else {
                    return Ok(None);
                };
                let mut operands = BTreeMap::new();
                let filled: BTreeSet<&str> = inputs
                    .iter()
                    .filter(|input| input.fills_nulls)
                    .map(Input::alias)
                    .collect();
                for (index, input) in inputs.iter().enumerate() {
                    let alias = input.alias();
                    match self.prepare(
                        metric,
                        members,
                        input,
                        &format!("/inputs/{index}"),
                        &helper(alias, "filtered"),
                        &helper(alias, "shifted"),
                    )? {
                        Some(operand) => {
                            operands.insert(alias.to_owned(), operand);
                        }
                        None => return Ok(None),
                    }
                }
                let mut derived = measure(
                    id,
                    cube::MeasureType::Number,
                    Some(render(parsed, &root.cube, &operands, &filled)),
                );
                let multi_stage = operands.values().any(|operand| operand.multi_stage);
                derived.multi_stage = multi_stage.then_some(true);
                self.add(metric, &root.cube, derived)?;
                Ok(Some(Operand {
                    multi_stage,
                    ..root
                }))
            }
        }
    }
}

/// Whether a metric is shifted or accumulated over time, itself or through
/// a metric it is built on.
fn over_time(catalogue: &Catalogue, metric: &TechnicalMetric) -> bool {
    matches!(metric.calculation, Calculation::Cumulative { .. })
        || metric.calculation.inputs().into_iter().any(|input| {
            input.offset_window.is_some()
                || catalogue
                    .technical_metric(&input.name)
                    .is_some_and(|built_on| over_time(catalogue, built_on))
        })
}

/// A member, or zero where it has no value. Every engine has `COALESCE`.
fn or_zero(member: &str) -> String {
    format!("COALESCE({member}, 0)")
}

/// An expression as SQL over references. Every operation is parenthesized,
/// and a division by zero gives no value instead of an error.
fn render(
    expr: &Expr,
    from: &str,
    operands: &BTreeMap<String, Operand>,
    filled: &BTreeSet<&str>,
) -> String {
    match expr {
        Expr::Number(number) => number.clone(),
        Expr::Name(name) => operands
            .get(name)
            .map(|operand| {
                let member = reference(from, &operand.cube, &operand.name);
                if filled.contains(name.as_str()) {
                    or_zero(&member)
                } else {
                    member
                }
            })
            .unwrap_or_default(),
        Expr::Negate(inner) => format!("(-{})", render(inner, from, operands, filled)),
        Expr::Binary {
            operation,
            left,
            right,
        } => {
            let (left, right) = (
                render(left, from, operands, filled),
                render(right, from, operands, filled),
            );
            match operation {
                Operation::Add => format!("({left} + {right})"),
                Operation::Subtract => format!("({left} - {right})"),
                Operation::Multiply => format!("({left} * {right})"),
                Operation::Divide => format!("({left} / NULLIF({right}, 0))"),
            }
        }
    }
}

/// Projects the catalogue. A catalogue with findings is not projected: its
/// findings are returned. An asset that cannot be projected is refused with
/// the rule `not_projectable` or `name_taken`; a model the kernel's own
/// validation does not accept is refused with `cube_model`.
pub fn project(catalogue: &Catalogue) -> Result<Projection, Vec<Finding>> {
    let findings = catalogue.check();
    if !findings.is_empty() {
        return Err(findings);
    }
    let mut refused = Vec::new();
    let cubes = catalogue
        .datasets()
        .map(|dataset| (dataset.id.clone(), dataset_cube(dataset, &mut refused)))
        .collect();
    let mut projector = Projector {
        catalogue,
        cubes,
        placed: BTreeMap::new(),
        taken: BTreeMap::new(),
        refused,
    };

    // A metric after the metrics it is built on. The second tier holds that
    // nothing is built on itself, so each round places at least one, until
    // those left are built on a metric that was refused.
    let mut waiting: Vec<&TechnicalMetric> = catalogue.technical_metrics().collect();
    let mut failed: Vec<String> = Vec::new();
    loop {
        let before = waiting.len();
        let mut later = Vec::new();
        for metric in waiting {
            let ready = metric.calculation.inputs().iter().all(|input| {
                catalogue.technical_metric(&input.name).is_none()
                    || projector.placed.contains_key(&input.name)
                    || failed.contains(&input.name)
            });
            if !ready {
                later.push(metric);
                continue;
            }
            // The second tier holds that the view exists.
            let Some(view) = projector.catalogue.view(&metric.view) else {
                continue;
            };
            let members = projector.catalogue.view_members(view);
            match projector.place(metric, view, &members) {
                Ok(Some(operand)) => {
                    if let Some(generated) = projector
                        .cubes
                        .get_mut(&operand.cube)
                        .and_then(|cube| cube.measures.iter_mut().find(|m| m.name == metric.id))
                    {
                        generated.title.clone_from(&metric.label);
                        generated.description.clone_from(&metric.description);
                        generated.meta = Some(json!({
                            "technical_metric": metric.id,
                            "business_metric": metric.implements.metric,
                            "version": metric.implements.version,
                        }));
                    }
                    projector
                        .taken
                        .entry(view.id.clone())
                        .or_default()
                        .entry(operand.path.clone())
                        .or_default()
                        .push(metric.id.clone());
                    projector.placed.insert(metric.id.clone(), operand);
                }
                Ok(None) => failed.push(metric.id.clone()),
                Err(finding) => {
                    projector.refused.push(finding);
                    failed.push(metric.id.clone());
                }
            }
        }
        if later.is_empty() || later.len() == before {
            break;
        }
        waiting = later;
    }

    let views: Vec<cube::View> = catalogue
        .views()
        .map(|view| {
            let mut taken = projector.taken.remove(&view.id).unwrap_or_default();
            let mut cubes: Vec<cube::ViewCube> = view
                .paths
                .iter()
                .map(|path| cube::ViewCube {
                    join_path: path.path.clone(),
                    includes: cube::Includes::Members(
                        path.measures
                            .iter()
                            .cloned()
                            .chain(path.fields.iter().map(|field| field.name.clone()))
                            .chain(taken.remove(&path.path).unwrap_or_default())
                            .collect(),
                    ),
                    excludes: Vec::new(),
                    prefix: None,
                })
                .collect();
            // A metric calculated in the root, when the view takes nothing
            // else in from there.
            if let Some(generated) = taken.remove(&view.root) {
                cubes.insert(
                    0,
                    cube::ViewCube {
                        join_path: view.root.clone(),
                        includes: cube::Includes::Members(generated),
                        excludes: Vec::new(),
                        prefix: None,
                    },
                );
            }
            cube::View {
                name: view.id.clone(),
                cubes,
                title: view.name.clone(),
                description: view.description.clone(),
                public: None,
                meta: None,
            }
        })
        .collect();

    let model = cube::Model {
        cubes: projector.cubes.into_values().collect(),
        views,
    };
    let mut refused = projector.refused;
    if refused.is_empty() {
        // The kernel has the last word on what a Cube model is.
        for issue in validate_model(&model) {
            let mut steps = issue.path.trim_start_matches('/').splitn(3, '/');
            let (list, index) = (
                steps.next(),
                steps.next().and_then(|i| i.parse::<usize>().ok()),
            );
            let rest = steps
                .next()
                .map(|rest| format!("/{rest}"))
                .unwrap_or_default();
            let (kind, id) = match (list, index) {
                (Some("cubes"), Some(index)) => (
                    AssetKind::Dataset,
                    model.cubes.get(index).map(|cube| cube.name.clone()),
                ),
                (Some("views"), Some(index)) => (
                    AssetKind::View,
                    model.views.get(index).map(|view| view.name.clone()),
                ),
                _ => (AssetKind::Dataset, None),
            };
            refused.push(refusal(
                kind,
                &id.unwrap_or_default(),
                rest,
                "cube_model",
                format!(
                    "The kernel does not accept the projected model: {} [{}]",
                    issue.message, issue.rule_id
                ),
            ));
        }
    }
    if !refused.is_empty() {
        refused.sort_by(|a, b| (a.kind, &a.id).cmp(&(b.kind, &b.id)));
        return Err(refused);
    }

    let mut metrics = BTreeMap::new();
    for business in catalogue.business_metrics() {
        let mut implementations: Vec<Implementation> = catalogue
            .implementations(&business.id)
            .into_iter()
            .filter_map(|metric| {
                let view = catalogue.view(&metric.view)?;
                let root = catalogue.dataset(&view.root)?;
                let members = catalogue.view_members(view);
                Some(Implementation {
                    technical_metric: metric.id.clone(),
                    version: metric.version,
                    view: view.id.clone(),
                    member: format!("{}.{}", view.id, metric.id),
                    time: format!("{}.{}", view.id, metric.agg_time_dimension),
                    time_required: over_time(catalogue, metric),
                    dimensions: members
                        .fields
                        .iter()
                        .filter_map(|(name, member)| {
                            Some((member.dimension?.to_owned(), format!("{}.{name}", view.id)))
                        })
                        .collect(),
                    data_source: root.data_source.clone(),
                    grain: metric.profile.grain,
                    freshness: metric.profile.freshness,
                    exactness: metric.profile.exactness,
                    tolerance: metric.profile.tolerance,
                    role: metric.profile.role,
                    priority: metric.priority,
                    from: metric.coverage.from.clone(),
                    to: metric.coverage.to.clone(),
                    scope: metric.coverage.scope.clone(),
                    definition: catalogue
                        .effective_definition(metric)
                        .map(|definition| definition.to_string())
                        .unwrap_or_default(),
                    differences: catalogue
                        .differences(metric)
                        .unwrap_or_default()
                        .iter()
                        .map(ToString::to_string)
                        .collect(),
                    deviation: metric.deviation.clone(),
                })
            })
            .collect();
        implementations.sort_by(|a, b| {
            (std::cmp::Reverse(a.priority), &a.technical_metric)
                .cmp(&(std::cmp::Reverse(b.priority), &b.technical_metric))
        });
        metrics.insert(
            business.id.clone(),
            MetricBinding {
                version: business.version,
                name: business.name.clone(),
                unit: business.unit.clone(),
                precision: business.precision,
                implementations,
            },
        );
    }
    let mut dimensions = BTreeMap::new();
    for implementation in metrics
        .values()
        .flat_map(|metric: &MetricBinding| &metric.implementations)
    {
        for id in implementation.dimensions.keys() {
            if let Some(dimension) = catalogue.dimension(id) {
                dimensions.insert(
                    id.clone(),
                    DimensionBinding {
                        name: dimension.name.clone(),
                        kind: dimension.kind,
                    },
                );
            }
        }
    }
    Ok(Projection {
        model,
        bindings: Bindings {
            schema: 1,
            metrics,
            dimensions,
        },
    })
}
