//! Every message of the two contracts as JSON, by one rule.
//!
//! A message is an object with its fields by their proto names; a `oneof` is
//! the field that is set; an absent optional field is `null`; a field whose
//! name ends in `_json` is parsed and placed under the name without the
//! suffix; an enumeration is its proto name without the enum's prefix, in
//! lower case with hyphens, and the unspecified value is `null`; the kind of
//! an asset is written as it is in a path. A cell is the value it holds.

use serde_json::{json, Value};

use crate::upstream::{catalogue, metric};

/// How a call ended, as far as the services say: the gateway turns each into
/// a status of its own.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Answer(Value),
    Refusal(Value),
    Failure(Value),
}

/// A `_json` field as a value; text that is not JSON stays text, and nothing
/// is `null`.
fn parsed(text: &str) -> Value {
    if text.is_empty() {
        return Value::Null;
    }
    serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_owned()))
}

fn optional(text: &Option<String>) -> Value {
    text.as_deref().map_or(Value::Null, |t| json!(t))
}

/// `REFERENCE_KIND_READS_TABLE` with the prefix `REFERENCE_KIND_` is
/// `reads-table`; an unspecified value is `null`.
fn short(name: &str, prefix: &str) -> Value {
    let rest = name.strip_prefix(prefix).unwrap_or(name);
    if rest == "UNSPECIFIED" {
        return Value::Null;
    }
    Value::String(rest.to_ascii_lowercase().replace('_', "-"))
}

/// The kind of an asset as a path writes it.
pub fn asset_kind_name(kind: catalogue::AssetKind) -> Option<&'static str> {
    use catalogue::AssetKind as K;
    Some(match kind {
        K::Unspecified => return None,
        K::Dimension => "dimension",
        K::Dataset => "dataset",
        K::AnalysisView => "view",
        K::BusinessMetric => "business-metric",
        K::TechnicalMetric => "technical-metric",
        K::Baseline => "baseline",
    })
}

/// The kind of an asset a path names, if it names one.
pub fn asset_kind_of(name: &str) -> Option<catalogue::AssetKind> {
    use catalogue::AssetKind as K;
    Some(match name {
        "dimension" => K::Dimension,
        "dataset" => K::Dataset,
        "view" => K::AnalysisView,
        "business-metric" => K::BusinessMetric,
        "technical-metric" => K::TechnicalMetric,
        "baseline" => K::Baseline,
        _ => return None,
    })
}

fn asset_kind(kind: i32) -> Value {
    catalogue::AssetKind::try_from(kind)
        .ok()
        .and_then(asset_kind_name)
        .map_or(Value::Null, |name| json!(name))
}

// The catalogue.

fn catalogue_refusal(refusal: catalogue::Refusal) -> Value {
    json!({
        "code": short(refusal.code().as_str_name(), "REFUSAL_CODE_"),
        "message": refusal.message,
        "at": optional(&refusal.at),
    })
}

fn catalogue_failure(failure: catalogue::Failure) -> Value {
    json!({
        "kind": short(failure.kind().as_str_name(), "FAILURE_KIND_"),
        "message": failure.message,
    })
}

fn checks(checks: catalogue::Checks) -> Value {
    json!({
        "passed": checks.passed,
        "failed": checks.failed,
        "not_run": checks.not_run,
        "required": checks.required,
        "period": parsed(&checks.period_json),
    })
}

fn release_record(record: catalogue::ReleaseRecord) -> Value {
    json!({
        "version": record.version,
        "model_digest": record.model_digest,
        "assets": record.assets.into_iter().map(|count| json!({
            "kind": asset_kind(count.kind),
            "count": count.count,
        })).collect::<Vec<_>>(),
        "checks": record.checks.map_or(Value::Null, checks),
    })
}

fn generated(generated: Option<catalogue::Generated>) -> Value {
    let Some(generated) = generated else {
        return Value::Null;
    };
    json!({
        "kind": short(generated.kind().as_str_name(), "GENERATED_KIND_"),
        "name": optional(&generated.name),
        "file": optional(&generated.file),
    })
}

fn summary(summary: catalogue::ObjectSummary) -> Value {
    json!({
        "kind": asset_kind(summary.kind),
        "id": summary.id,
        "version": summary.version,
        "name": optional(&summary.name),
        "owner": optional(&summary.owner),
        "generated": generated(summary.generated),
    })
}

fn model_file(file: catalogue::ModelFile) -> Value {
    json!({
        "path": file.path,
        "kind": short(file.kind().as_str_name(), "MODEL_FILE_KIND_"),
        "name": file.name,
        "text": optional(&file.text),
    })
}

fn node(node: catalogue::Node) -> Value {
    json!({
        "kind": short(node.kind().as_str_name(), "NODE_KIND_"),
        "asset_kind": asset_kind(node.asset_kind),
        "id": node.id,
        "data_source": optional(&node.data_source),
    })
}

fn reference(reference: catalogue::Reference) -> Value {
    let how = short(reference.how().as_str_name(), "REFERENCE_KIND_");
    json!({
        "from": reference.from.map_or(Value::Null, node),
        "to": reference.to.map_or(Value::Null, node),
        "how": how,
    })
}

fn nodes(nodes: Vec<catalogue::Node>) -> Vec<Value> {
    nodes.into_iter().map(node).collect()
}

fn references(references: Vec<catalogue::Reference>) -> Vec<Value> {
    references.into_iter().map(reference).collect()
}

pub fn list_releases(response: catalogue::ListReleasesResponse) -> Option<Outcome> {
    use catalogue::list_releases_response::Result as R;
    Some(match response.result? {
        R::Releases(releases) => Outcome::Answer(json!({
            "releases": releases.releases.into_iter().map(release_record).collect::<Vec<_>>(),
        })),
        R::Failure(failure) => Outcome::Failure(catalogue_failure(failure)),
    })
}

pub fn list_objects(response: catalogue::ListObjectsResponse) -> Option<Outcome> {
    use catalogue::list_objects_response::Result as R;
    Some(match response.result? {
        R::Objects(objects) => Outcome::Answer(json!({
            "objects": objects.objects.into_iter().map(summary).collect::<Vec<_>>(),
        })),
        R::Failure(failure) => Outcome::Failure(catalogue_failure(failure)),
    })
}

pub fn get_object(response: catalogue::GetObjectResponse) -> Option<Outcome> {
    use catalogue::get_object_response::Result as R;
    Some(match response.result? {
        R::Object(object) => Outcome::Answer(json!({
            "summary": object.summary.map_or(Value::Null, summary),
            "file": object.file,
            "digest": object.digest,
            "definition_text": object.definition_text,
            "definition": parsed(&object.definition_json),
            "facts": parsed(&object.facts_json),
            "checks": object.checks_json.as_deref().map_or(Value::Null, parsed),
        })),
        R::Refusal(refusal) => Outcome::Refusal(catalogue_refusal(refusal)),
        R::Failure(failure) => Outcome::Failure(catalogue_failure(failure)),
    })
}

pub fn get_generated_model(response: catalogue::GetGeneratedModelResponse) -> Option<Outcome> {
    use catalogue::get_generated_model_response::Result as R;
    Some(match response.result? {
        R::Model(model) => Outcome::Answer(json!({
            "model_digest": model.model_digest,
            "files": model.files.into_iter().map(model_file).collect::<Vec<_>>(),
        })),
        R::Refusal(refusal) => Outcome::Refusal(catalogue_refusal(refusal)),
        R::Failure(failure) => Outcome::Failure(catalogue_failure(failure)),
    })
}

pub fn get_lineage(response: catalogue::GetLineageResponse) -> Option<Outcome> {
    use catalogue::get_lineage_response::Result as R;
    Some(match response.result? {
        R::Lineage(lineage) => Outcome::Answer(json!({
            "nodes": nodes(lineage.nodes),
            "references": references(lineage.references),
            "focus": lineage.focus.map_or(Value::Null, |focus| json!({
                "references": references(focus.references),
                "referenced_by": references(focus.referenced_by),
                "depends_on": nodes(focus.depends_on),
                "dependents": nodes(focus.dependents),
            })),
        })),
        R::Refusal(refusal) => Outcome::Refusal(catalogue_refusal(refusal)),
        R::Failure(failure) => Outcome::Failure(catalogue_failure(failure)),
    })
}

// The metric service.

fn metric_refusal(refusal: metric::Refusal) -> Value {
    json!({
        "code": short(refusal.code().as_str_name(), "REFUSAL_CODE_"),
        "message": refusal.message,
        "at": optional(&refusal.at),
        "considered": refusal.considered_json.as_deref().map_or(Value::Null, parsed),
    })
}

fn metric_failure(failure: metric::Failure) -> Value {
    json!({
        "kind": short(failure.kind().as_str_name(), "FAILURE_KIND_"),
        "message": failure.message,
    })
}

fn cell(cell: metric::Cell) -> Value {
    use metric::cell::Value as V;
    match cell.value {
        Some(V::Text(text)) => Value::String(text),
        Some(V::Number(number)) => json!(number),
        Some(V::Boolean(boolean)) => Value::Bool(boolean),
        Some(V::Null(_)) | None => Value::Null,
    }
}

pub fn compute(response: metric::ComputeResponse) -> Option<Outcome> {
    use metric::compute_response::Result as R;
    Some(match response.result? {
        R::Answer(answer) => Outcome::Answer(json!({
            "columns": answer.columns.into_iter().map(|column| json!({
                "id": column.id,
                "kind": short(column.kind().as_str_name(), "COLUMN_KIND_"),
            })).collect::<Vec<_>>(),
            "rows": answer.rows.into_iter().map(|row| {
                Value::Array(row.cells.into_iter().map(cell).collect())
            }).collect::<Vec<_>>(),
            "basis": parsed(&answer.basis_json),
        })),
        R::Refusal(refusal) => Outcome::Refusal(metric_refusal(refusal)),
        R::Failure(failure) => Outcome::Failure(metric_failure(failure)),
    })
}

pub fn check(response: metric::CheckResponse) -> Option<Outcome> {
    use metric::check_response::Result as R;
    Some(match response.result? {
        R::PlanJson(plan) => Outcome::Answer(parsed(&plan)),
        R::Refusal(refusal) => Outcome::Refusal(metric_refusal(refusal)),
        R::Failure(failure) => Outcome::Failure(metric_failure(failure)),
    })
}

pub fn list_metrics(response: metric::ListMetricsResponse) -> Option<Outcome> {
    use metric::list_metrics_response::Result as R;
    Some(match response.result? {
        R::Metrics(metrics) => Outcome::Answer(json!({
            "metrics": metrics.metrics.into_iter().map(|metric| json!({
                "id": metric.id,
                "version": metric.version,
                "name": metric.name,
                "unit": optional(&metric.unit),
                "implementations": metric.implementations,
            })).collect::<Vec<_>>(),
        })),
        R::Failure(failure) => Outcome::Failure(metric_failure(failure)),
    })
}

pub fn get_metric(response: metric::GetMetricResponse) -> Option<Outcome> {
    use metric::get_metric_response::Result as R;
    Some(match response.result? {
        R::MetricJson(metric) => Outcome::Answer(parsed(&metric)),
        R::Refusal(refusal) => Outcome::Refusal(metric_refusal(refusal)),
        R::Failure(failure) => Outcome::Failure(metric_failure(failure)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_the_rule() {
        assert_eq!(
            short("REFERENCE_KIND_READS_TABLE", "REFERENCE_KIND_"),
            "reads-table"
        );
        assert_eq!(
            short("FAILURE_KIND_UNSPECIFIED", "FAILURE_KIND_"),
            Value::Null
        );
        assert_eq!(asset_kind(3), "view");
        assert_eq!(asset_kind(0), Value::Null);
        assert_eq!(
            asset_kind_of("business-metric"),
            Some(catalogue::AssetKind::BusinessMetric)
        );
        assert_eq!(asset_kind_of("views"), None);
        assert_eq!(parsed(r#"{"from":"2026-01-01"}"#)["from"], "2026-01-01");
        assert_eq!(parsed(""), Value::Null);
        assert_eq!(parsed("not json"), "not json");
    }

    #[test]
    fn a_oneof_that_is_not_set_is_no_outcome() {
        assert_eq!(check(metric::CheckResponse { result: None }), None);
        let cells = metric::Row {
            cells: vec![
                metric::Cell {
                    value: Some(metric::cell::Value::Text("MOTOR".to_owned())),
                },
                metric::Cell {
                    value: Some(metric::cell::Value::Number(5450.0)),
                },
                metric::Cell {
                    value: Some(metric::cell::Value::Null(metric::Null {})),
                },
                metric::Cell { value: None },
            ],
        };
        let values: Vec<Value> = cells.cells.into_iter().map(cell).collect();
        assert_eq!(
            values,
            vec![json!("MOTOR"), json!(5450.0), Value::Null, Value::Null]
        );
    }
}
