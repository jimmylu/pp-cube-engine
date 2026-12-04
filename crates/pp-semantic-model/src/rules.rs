//! What a document must satisfy beyond the shape of its keys, and can be
//! judged from the document alone.

use std::collections::BTreeSet;

use pp_cube_model::Operator;
use serde_json::Value;

use crate::asset::{
    Additivity, Aggregation, AnalysisView, Asset, Baseline, Calculation, DataType, Dataset,
    Dimension, DimensionKind, Exactness, Input, Role, TechnicalMetric,
};
use crate::expr;
use crate::load::Issue;

struct Report<'a>(&'a mut Vec<Issue>);

impl Report<'_> {
    fn add(&mut self, path: impl Into<String>, rule: &str, message: impl Into<String>) {
        self.0.push(Issue {
            path: path.into(),
            rule: rule.to_owned(),
            message: message.into(),
        });
    }
}

pub(crate) fn check(asset: &Asset, document: &Value, issues: &mut Vec<Issue>) {
    let mut report = Report(issues);
    match asset {
        Asset::Dimension(dimension) => check_dimension(dimension, &mut report),
        Asset::Dataset(dataset) => check_dataset(dataset, &mut report),
        Asset::View(view) => check_view(view, &mut report),
        Asset::BusinessMetric(_) => {}
        Asset::Baseline(baseline) => check_baseline(baseline, &mut report),
        Asset::TechnicalMetric(metric) => check_technical_metric(metric, document, &mut report),
    }
}

fn check_baseline(baseline: &Baseline, report: &mut Report<'_>) {
    let mut seen = BTreeSet::new();
    for (index, row) in baseline.rows.iter().enumerate() {
        let at = format!("/rows/{index}");
        // Both are `yyyy-mm-dd`, so the order of the text is the order in time.
        if row.period.from > row.period.to {
            report.add(
                format!("{at}/period/to"),
                "period",
                format!("`{}` is before `{}`", row.period.to, row.period.from),
            );
        }
        if !seen.insert((&row.period, &row.slice)) {
            report.add(
                at,
                "unique",
                "There is already a value for this period and this slice",
            );
        }
    }
}

fn check_dimension(dimension: &Dimension, report: &mut Report<'_>) {
    let listed = !dimension.values.is_empty();
    let governed = dimension.master_data.is_some();
    match dimension.kind {
        DimensionKind::Categorical => {
            if listed == governed {
                report.add(
                    "",
                    "values",
                    "A categorical dimension has either `values` or `master_data`, one of the two",
                );
            }
        }
        DimensionKind::Entity => {
            if listed {
                report.add(
                    "/values",
                    "values",
                    "An entity dimension does not list its values",
                );
            }
        }
        DimensionKind::Time => {
            if listed {
                report.add("/values", "values", "A time dimension has no values");
            }
            if governed {
                report.add(
                    "/master_data",
                    "values",
                    "A time dimension has no master data",
                );
            }
            if dimension.data_type != DataType::Time {
                report.add(
                    "/data_type",
                    "value",
                    "The data type of a time dimension is `time`",
                );
            }
        }
    }
    let mut seen = BTreeSet::new();
    for (index, value) in dimension.values.iter().enumerate() {
        if !seen.insert(&value.value) {
            report.add(
                format!("/values/{index}/value"),
                "unique",
                format!("The value `{}` is listed twice", value.value),
            );
        }
    }
    let mut seen = BTreeSet::new();
    for (index, attribute) in dimension.attributes.iter().enumerate() {
        if !seen.insert(&attribute.name) {
            report.add(
                format!("/attributes/{index}/name"),
                "unique",
                format!("The attribute `{}` is named twice", attribute.name),
            );
        }
    }
    if dimension.parent.as_deref() == Some(dimension.id.as_str()) {
        report.add("/parent", "reference", "A dimension is not its own parent");
    }
}

fn check_filter_values(operator: Operator, values: &[String], path: &str, report: &mut Report<'_>) {
    let takes_none = matches!(operator, Operator::Set | Operator::NotSet);
    if takes_none && !values.is_empty() {
        report.add(
            format!("{path}/values"),
            "filter_values",
            "This operator asks whether there is a value and takes none",
        );
    }
    if !takes_none && values.is_empty() {
        report.add(
            path,
            "filter_values",
            "This operator needs at least one value",
        );
    }
}

fn check_dataset(dataset: &Dataset, report: &mut Report<'_>) {
    let fields: BTreeSet<&str> = dataset
        .fields
        .iter()
        .map(|field| field.name.as_str())
        .collect();
    let mut seen = BTreeSet::new();
    for (index, field) in dataset.fields.iter().enumerate() {
        if !seen.insert(field.name.as_str()) {
            report.add(
                format!("/fields/{index}/name"),
                "unique",
                format!("The name `{}` is used twice in this dataset", field.name),
            );
        }
    }
    for (index, name) in dataset.grain.iter().enumerate() {
        if !fields.contains(name.as_str()) {
            report.add(
                format!("/grain/{index}"),
                "reference",
                format!("`{name}` is not a field of this dataset"),
            );
        }
    }
    for (index, measure) in dataset.measures.iter().enumerate() {
        let at = format!("/measures/{index}");
        if !seen.insert(measure.name.as_str()) {
            report.add(
                format!("{at}/name"),
                "unique",
                format!("The name `{}` is used twice in this dataset", measure.name),
            );
        }
        match (measure.agg, &measure.expr) {
            (Aggregation::Count, Some(_)) => report.add(
                format!("{at}/expr"),
                "measure_expr",
                "A count counts rows and has no `expr`; a filter narrows it",
            ),
            (Aggregation::Count, None) => {}
            (_, None) => report.add(
                at.clone(),
                "measure_expr",
                "This aggregation needs an `expr`: what it aggregates",
            ),
            (_, Some(expr)) => {
                if !fields.contains(expr.as_str()) {
                    report.add(
                        format!("{at}/expr"),
                        "reference",
                        format!("`{expr}` is not a field of this dataset"),
                    );
                }
            }
        }
        let summable = match measure.agg {
            Aggregation::Sum | Aggregation::Count => true,
            Aggregation::CountDistinct
            | Aggregation::CountDistinctApprox
            | Aggregation::Avg
            | Aggregation::Min
            | Aggregation::Max => false,
        };
        if !summable && measure.additivity == Additivity::Additive {
            report.add(
                format!("{at}/additivity"),
                "additivity",
                "A distinct count, an average, a minimum or a maximum cannot be summed and is not `additive`",
            );
        }
        for (position, filter) in measure.filters.iter().enumerate() {
            let at = format!("{at}/filters/{position}");
            if !fields.contains(filter.field.as_str()) {
                report.add(
                    format!("{at}/field"),
                    "reference",
                    format!("`{}` is not a field of this dataset", filter.field),
                );
            }
            check_filter_values(filter.operator, &filter.values, &at, report);
        }
    }
    for (index, filter) in dataset.mandatory_filters.iter().enumerate() {
        let at = format!("/mandatory_filters/{index}");
        if !fields.contains(filter.field.as_str()) {
            report.add(
                format!("{at}/field"),
                "reference",
                format!("`{}` is not a field of this dataset", filter.field),
            );
        }
        check_filter_values(filter.operator, &filter.values, &at, report);
    }
    let mut targets = BTreeSet::new();
    for (index, join) in dataset.joins.iter().enumerate() {
        let at = format!("/joins/{index}");
        if join.to == dataset.id {
            report.add(
                format!("{at}/to"),
                "reference",
                "A dataset does not join to itself",
            );
        }
        if !targets.insert(join.to.as_str()) {
            report.add(
                format!("{at}/to"),
                "unique",
                format!("There is already a join to `{}`", join.to),
            );
        }
        for (position, key) in join.on.iter().enumerate() {
            if !fields.contains(key.field.as_str()) {
                report.add(
                    format!("{at}/on/{position}/field"),
                    "reference",
                    format!("`{}` is not a field of this dataset", key.field),
                );
            }
        }
    }
}

fn check_view(view: &AnalysisView, report: &mut Report<'_>) {
    let mut paths = BTreeSet::new();
    let mut members = BTreeSet::new();
    for (index, path) in view.paths.iter().enumerate() {
        let at = format!("/paths/{index}");
        if path.datasets().next() != Some(view.root.as_str()) {
            report.add(
                format!("{at}/path"),
                "root",
                format!(
                    "Every path of this view starts at its root, `{}`",
                    view.root
                ),
            );
        }
        if !paths.insert(path.path.as_str()) {
            report.add(
                format!("{at}/path"),
                "unique",
                format!("The path `{}` is written twice", path.path),
            );
        }
        if path.measures.is_empty() && path.fields.is_empty() {
            report.add(
                at.clone(),
                "takes_nothing",
                "This path takes in no measure and no field",
            );
        }
        for (position, measure) in path.measures.iter().enumerate() {
            if !members.insert(measure.as_str()) {
                report.add(
                    format!("{at}/measures/{position}"),
                    "unique",
                    format!("The view already has a member named `{measure}`"),
                );
            }
        }
        for (position, field) in path.fields.iter().enumerate() {
            if !members.insert(field.name.as_str()) {
                report.add(
                    format!("{at}/fields/{position}"),
                    "unique",
                    format!("The view already has a member named `{}`", field.name),
                );
            }
        }
    }
}

fn check_input(input: &Input, path: &str, report: &mut Report<'_>) {
    for (index, filter) in input.filter.iter().enumerate() {
        check_filter_values(
            filter.operator,
            &filter.values,
            &format!("{path}/filter/{index}"),
            report,
        );
    }
}

fn check_technical_metric(metric: &TechnicalMetric, document: &Value, report: &mut Report<'_>) {
    match &metric.calculation {
        Calculation::Simple { input } => check_input(input, "/input", report),
        Calculation::Ratio {
            numerator,
            denominator,
        } => {
            check_input(numerator, "/numerator", report);
            check_input(denominator, "/denominator", report);
        }
        Calculation::Derived { expr, inputs, .. } => {
            let mut aliases = BTreeSet::new();
            for (index, input) in inputs.iter().enumerate() {
                let at = format!("/inputs/{index}");
                check_input(input, &at, report);
                if !aliases.insert(input.alias()) {
                    report.add(
                        at,
                        "unique",
                        format!(
                            "Two inputs are called `{}`; give one of them an `alias`",
                            input.alias()
                        ),
                    );
                }
            }
            match expr::parse(expr) {
                Err(error) => report.add("/expr", "expr", error.to_string()),
                Ok(parsed) => {
                    let used = parsed.names();
                    for name in &used {
                        if !aliases.contains(name) {
                            report.add(
                                "/expr",
                                "alias",
                                format!("`{name}` is not an input of this metric"),
                            );
                        }
                    }
                    for (index, input) in inputs.iter().enumerate() {
                        if !used.contains(input.alias()) {
                            report.add(
                                format!("/inputs/{index}"),
                                "unused",
                                format!("The expression does not use `{}`", input.alias()),
                            );
                        }
                    }
                }
            }
        }
        Calculation::Cumulative { input, .. } => {
            check_input(input, "/input", report);
            let has = |key: &str| document.get(key).is_some();
            match (has("window"), has("grain_to_date")) {
                (true, true) => report.add(
                    "/grain_to_date",
                    "window",
                    "A cumulative metric has `window` or `grain_to_date`, not both",
                ),
                (false, false) => report.add(
                    "",
                    "window",
                    "A cumulative metric needs `window` or `grain_to_date`",
                ),
                _ => {}
            }
            if input.offset_window.is_some() {
                report.add(
                    "/input/offset_window",
                    "window",
                    "The input of a cumulative metric is not shifted in time",
                );
            }
        }
    }
    if metric.deviation.is_some() && metric.profile.role == Role::Primary {
        report.add(
            "/deviation",
            "deviation",
            "The primary implementation is what the others are compared with; it has no `deviation`",
        );
    }
    match (metric.profile.exactness, metric.profile.tolerance) {
        (Exactness::Approximate, None) => report.add(
            "/profile",
            "tolerance",
            "An approximate implementation states its `tolerance`",
        ),
        (Exactness::Exact, Some(_)) => report.add(
            "/profile/tolerance",
            "tolerance",
            "An exact implementation has no `tolerance`",
        ),
        _ => {}
    }
    if let (Some(from), Some(to)) = (&metric.coverage.from, &metric.coverage.to) {
        // Both are `yyyy-mm-dd`, so the order of the text is the order in time.
        if from > to {
            report.add(
                "/coverage/to",
                "coverage",
                format!("`{to}` is before `{from}`"),
            );
        }
    }
}
