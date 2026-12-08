//! What the catalogue derives for an asset, beyond its document. Most asset
//! types are read and not written, so what is derived is built here, key by
//! key, from the typed asset.

use pp_semantic_model::{
    Additivity, Aggregation, AnalysisView, Asset, Baseline, BusinessMetric, Calculation, DataType,
    Dataset, DatasetField, Dimension, Duration, FieldFilter, Input, MemberFilter, Relationship,
    TechnicalMetric, TimeUnit, Window,
};
use serde_json::{json, Value};

use crate::open::Release;

pub(crate) fn of(release: &Release, asset: &Asset) -> Value {
    match asset {
        // A dimension is as declared: its values, attributes and parent.
        Asset::Dimension(_) => json!({}),
        Asset::Dataset(dataset) => dataset_facts(dataset),
        Asset::View(view) => view_facts(release, view),
        Asset::BusinessMetric(metric) => business_facts(release, metric),
        Asset::Baseline(baseline) => baseline_facts(release, baseline),
        Asset::TechnicalMetric(metric) => technical_facts(release, metric),
    }
}

fn data_type(data_type: DataType) -> &'static str {
    match data_type {
        DataType::String => "string",
        DataType::Number => "number",
        DataType::Boolean => "boolean",
        DataType::Time => "time",
    }
}

fn aggregation(agg: Aggregation) -> &'static str {
    match agg {
        Aggregation::Sum => "sum",
        Aggregation::Count => "count",
        Aggregation::CountDistinct => "count_distinct",
        Aggregation::CountDistinctApprox => "count_distinct_approx",
        Aggregation::Min => "min",
        Aggregation::Max => "max",
        Aggregation::Avg => "avg",
    }
}

fn additivity(additivity: Additivity) -> &'static str {
    match additivity {
        Additivity::Additive => "additive",
        Additivity::SemiAdditive => "semi_additive",
        Additivity::NonAdditive => "non_additive",
    }
}

fn relationship(relationship: Relationship) -> &'static str {
    match relationship {
        Relationship::ManyToOne => "many_to_one",
        Relationship::OneToOne => "one_to_one",
        Relationship::OneToMany => "one_to_many",
    }
}

fn time_unit(unit: TimeUnit) -> &'static str {
    match unit {
        TimeUnit::Day => "day",
        TimeUnit::Week => "week",
        TimeUnit::Month => "month",
        TimeUnit::Quarter => "quarter",
        TimeUnit::Year => "year",
    }
}

fn duration(duration: Duration) -> Value {
    json!({ "count": duration.count, "unit": time_unit(duration.unit) })
}

fn operator(operator: pp_cube_model::Operator) -> Value {
    serde_json::to_value(operator).unwrap_or(Value::Null)
}

fn field_filter(filter: &FieldFilter) -> Value {
    json!({
        "field": filter.field,
        "operator": operator(filter.operator),
        "values": filter.values,
    })
}

fn member_filter(filter: &MemberFilter) -> Value {
    json!({
        "member": filter.member,
        "operator": operator(filter.operator),
        "values": filter.values,
    })
}

/// The columns a field reads. A field without `expr` reads the column of its
/// name. One with `expr` reads the columns the expression names as
/// `{CUBE}.<column>`; nothing is parsed as SQL, so an expression that names
/// none in that form is shown as reading none.
fn columns(field: &DatasetField) -> Vec<String> {
    let Some(expr) = &field.expr else {
        return vec![field.name.clone()];
    };
    let mut columns: Vec<String> = Vec::new();
    let mut rest = expr.as_str();
    while let Some(at) = rest.find("{CUBE}.") {
        rest = &rest[at + "{CUBE}.".len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let column = &rest[..end];
        if !column.is_empty() && !columns.iter().any(|known| known == column) {
            columns.push(column.to_owned());
        }
        rest = &rest[end..];
    }
    columns
}

fn dataset_facts(dataset: &Dataset) -> Value {
    json!({
        "grain": dataset.grain,
        "fields": dataset.fields.iter().map(|field| json!({
            "name": field.name,
            "type": data_type(field.data_type),
            "dimension": field.dimension,
            "description": field.description,
            "columns": columns(field),
        })).collect::<Vec<_>>(),
        "measures": dataset.measures.iter().map(|measure| json!({
            "name": measure.name,
            "agg": aggregation(measure.agg),
            // The field that is aggregated; null for a count of rows.
            "field": measure.expr,
            "additivity": additivity(measure.additivity),
            "filters": measure.filters.iter().map(field_filter).collect::<Vec<_>>(),
            "unit": measure.unit,
            "description": measure.description,
        })).collect::<Vec<_>>(),
        "joins": dataset.joins.iter().map(|join| json!({
            "to": join.to,
            "relationship": relationship(join.relationship),
            "on": join.on.iter().map(|key| json!({
                "field": key.field,
                "to_field": key.to_field,
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "mandatory_filters": dataset.mandatory_filters.iter().map(field_filter).collect::<Vec<_>>(),
        "limits": dataset.limits.as_ref().map(|limits| json!({
            "max_rows": limits.max_rows,
            "time_range_required": limits.time_range_required,
        })),
    })
}

fn view_facts(release: &Release, view: &AnalysisView) -> Value {
    let members = release.catalogue.view_members(view);
    let reached: Vec<&str> = members
        .fields
        .values()
        .filter_map(|member| member.dimension)
        .collect();
    let unreached: Vec<&str> = release
        .catalogue
        .dimensions()
        .map(|dimension: &Dimension| dimension.id.as_str())
        .filter(|id| !reached.contains(id))
        .collect();
    json!({
        "root": view.root,
        "paths": view.paths.iter().map(|path| json!({
            "path": path.path,
            "measures": path.measures,
            "fields": path.fields.iter().map(|field| json!({
                "name": field.name,
                "dimension": field.dimension,
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "members": {
            "measures": members.measures.iter().map(|(name, member)| json!({
                "name": name,
                "path": member.path,
                "dataset": member.dataset.id,
                "agg": aggregation(member.measure.agg),
                "additivity": additivity(member.measure.additivity),
            })).collect::<Vec<_>>(),
            "fields": members.fields.iter().map(|(name, member)| json!({
                "name": name,
                "path": member.path,
                "dataset": member.dataset.id,
                "type": data_type(member.field.data_type),
                "dimension": member.dimension,
            })).collect::<Vec<_>>(),
        },
        "unreached_dimensions": unreached,
    })
}

/// The binding file's entry for the business metric: its implementations in
/// the order they are tried, which is what `GetMetric` returns.
fn business_facts(release: &Release, metric: &BusinessMetric) -> Value {
    match release.bindings.metrics.get(&metric.id) {
        Some(binding) => {
            let mut facts = serde_json::to_value(binding).unwrap_or_else(|_| json!({}));
            facts["id"] = Value::from(metric.id.clone());
            facts
        }
        None => json!({ "id": metric.id }),
    }
}

fn baseline_facts(release: &Release, baseline: &Baseline) -> Value {
    let reconciled_by: Vec<&str> = release
        .catalogue
        .technical_metrics()
        .filter(|metric| {
            metric
                .baseline
                .as_ref()
                .is_some_and(|reference| reference.source == baseline.id)
        })
        .map(|metric| metric.id.as_str())
        .collect();
    json!({
        "metric": baseline.metric,
        "source": baseline.source,
        "rows": baseline.rows.iter().map(|row| json!({
            "period": row.period,
            "where": row.slice,
            "value": row.value,
        })).collect::<Vec<_>>(),
        "reconciled_by": reconciled_by,
    })
}

fn input(input: &Input) -> Value {
    json!({
        "name": input.name,
        "alias": input.alias,
        "filter": input.filter.iter().map(member_filter).collect::<Vec<_>>(),
        "offset_window": input.offset_window.map(duration),
        "fills_nulls": input.fills_nulls,
    })
}

fn technical_facts(release: &Release, metric: &TechnicalMetric) -> Value {
    let (expression, window) = match &metric.calculation {
        Calculation::Derived { expr, .. } => (Some(expr.as_str()), None),
        Calculation::Cumulative { window, .. } => (
            None,
            window.map(|window| match window {
                Window::Trailing(length) => json!({ "trailing": duration(length) }),
                Window::ToDate(unit) => json!({ "to_date": time_unit(unit) }),
            }),
        ),
        _ => (None, None),
    };
    let member = release
        .bindings
        .metrics
        .get(&metric.implements.metric)
        .and_then(|binding| {
            binding
                .implementations
                .iter()
                .find(|implementation| implementation.technical_metric == metric.id)
        })
        .map(|implementation| implementation.member.clone());
    json!({
        "implements": {
            "metric": metric.implements.metric,
            "version": metric.implements.version,
        },
        "view": metric.view,
        "calculation": metric.calculation.name(),
        "expr": expression,
        "inputs": metric.calculation.inputs().into_iter().map(input).collect::<Vec<_>>(),
        "window": window,
        "agg_time_dimension": metric.agg_time_dimension,
        "profile": {
            "grain": metric.profile.grain,
            "freshness": metric.profile.freshness,
            "exactness": metric.profile.exactness,
            "tolerance": metric.profile.tolerance,
            "role": metric.profile.role,
        },
        "coverage": {
            "from": metric.coverage.from,
            "to": metric.coverage.to,
            "scope": metric.coverage.scope,
        },
        "priority": metric.priority,
        "baseline": metric.baseline.as_ref().map(|reference| json!({
            "source": reference.source,
            "tolerance": reference.tolerance,
        })),
        "deviation": metric.deviation,
        // What it computes, said without its own names; null where it does
        // not expand, which the second tier reports.
        "effective_definition": release.catalogue.effective_definition(metric).map(|definition| definition.to_string()),
        // Empty for the primary implementation, which differs from nobody.
        "differences": release.catalogue.differences(metric).unwrap_or_default().iter().map(ToString::to_string).collect::<Vec<_>>(),
        // The member to ask the kernel for, as the binding file has it.
        "member": member,
    })
}
