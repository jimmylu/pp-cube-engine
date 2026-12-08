//! The meta-model through its public interface.

use std::path::Path;

use pp_cube_model::Operator;
use pp_semantic_model::{
    json_schema, load, load_value, parse_expr, Asset, AssetKind, Calculation, Expr, Issue,
    Operation, Relationship, TimeUnit, Window,
};
use serde_json::{json, Value};

/// The example assets: kind, file name, text.
fn examples() -> Vec<(AssetKind, String, String)> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
    let mut examples = Vec::new();
    for kind in AssetKind::ALL {
        let mut files: Vec<_> = std::fs::read_dir(assets.join(kind.directory()))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        files.sort();
        for file in files {
            examples.push((
                kind,
                file.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read_to_string(&file).unwrap(),
            ));
        }
    }
    examples
}

fn example(kind: AssetKind, name: &str) -> Value {
    let text = examples()
        .into_iter()
        .find(|(of, file, _)| *of == kind && file == &format!("{name}.yaml"))
        .unwrap_or_else(|| panic!("no example {name}"))
        .2;
    serde_norway::from_str(&text).unwrap()
}

/// The issues of `document` after `change` was applied to it.
fn issues_after(kind: AssetKind, name: &str, change: impl FnOnce(&mut Value)) -> Vec<Issue> {
    let mut document = example(kind, name);
    change(&mut document);
    load_value(kind, &document).err().unwrap_or_default()
}

#[track_caller]
fn assert_issue(issues: &[Issue], path: &str, rule: &str) {
    assert!(
        issues
            .iter()
            .any(|issue| issue.path == path && issue.rule == rule),
        "no issue `{rule}` at `{path}` in {issues:#?}"
    );
}

// scenario: P1-META-001
#[test]
fn a_document_of_each_kind_loads_as_its_type() {
    let examples = examples();
    for kind in AssetKind::ALL {
        assert!(examples.iter().any(|(of, _, _)| *of == kind), "{kind:?}");
        assert_eq!(AssetKind::from_directory(kind.directory()), Some(kind));
    }
    for (kind, file, text) in &examples {
        let asset = load(*kind, text).unwrap_or_else(|issues| panic!("{file}: {issues:#?}"));
        assert_eq!(asset.kind(), *kind);
        assert_eq!(format!("{}.yaml", asset.id()), *file);
        assert!(asset.version() >= 1);
    }

    let Asset::TechnicalMetric(metric) = load_value(
        AssetKind::TechnicalMetric,
        &example(AssetKind::TechnicalMetric, "tm_indemnity_severity"),
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(metric.implements.metric, "indemnity_severity");
    assert_eq!(metric.implements.version, 2);
    let Calculation::Ratio {
        numerator,
        denominator,
    } = &metric.calculation
    else {
        panic!()
    };
    assert_eq!(numerator.name, "paid_total");
    assert_eq!(numerator.filter[0].operator, Operator::Equals);
    assert_eq!(numerator.filter[0].values, ["INDEMNITY"]);
    assert_eq!(denominator.name, "claim_count");
    assert_eq!(metric.priority, 10);

    // The same document written as JSON is the same asset.
    let as_json = example(AssetKind::TechnicalMetric, "tm_indemnity_severity").to_string();
    assert_eq!(
        load(AssetKind::TechnicalMetric, &as_json).unwrap(),
        Asset::TechnicalMetric(metric)
    );
}

// scenario: P1-META-002
#[test]
fn every_fault_of_a_document_is_reported_with_its_place_rule_and_reason() {
    let issues = issues_after(AssetKind::Dataset, "claim_payments", |document| {
        document["colour"] = json!("blue");
        document["fields"][2]["nullable"] = json!(true);
        document.as_object_mut().unwrap().remove("table");
        document["grain"] = json!("payment_id");
        document["measures"][0]["agg"] = json!("median");
        document["version"] = json!(0);
    });
    assert_issue(&issues, "/colour", "unknown_key");
    assert_issue(&issues, "/fields/2/nullable", "unknown_key");
    assert_issue(&issues, "", "required");
    assert_issue(&issues, "/grain", "type");
    assert_issue(&issues, "/measures/0/agg", "value");
    assert_issue(&issues, "/version", "minimum");
    assert_eq!(issues.len(), 6, "{issues:#?}");
    for issue in &issues {
        assert!(!issue.message.is_empty());
    }
    let missing = issues
        .iter()
        .find(|issue| issue.rule == "required")
        .unwrap();
    assert!(missing.message.contains("`table`"), "{}", missing.message);
    let unknown = issues.iter().find(|issue| issue.path == "/colour").unwrap();
    assert!(
        unknown.message.contains("data_source"),
        "the keys are named: {}",
        unknown.message
    );
    assert_eq!(
        unknown.to_string(),
        format!("/colour: {} [unknown_key]", unknown.message)
    );
}

// scenario: P1-META-003
#[test]
fn text_that_is_not_a_document_is_one_issue() {
    let issues = load(AssetKind::BusinessMetric, "id: [unclosed").unwrap_err();
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].rule, "syntax");

    let issues = load(AssetKind::BusinessMetric, "id: a\nid: b\n").unwrap_err();
    assert_eq!(issues[0].rule, "syntax", "a key written twice: {issues:?}");

    let issues = load(AssetKind::BusinessMetric, "1: a\ntrue: b\n? [x]\n: c\n").unwrap_err();
    assert_eq!(
        issues[0].rule, "syntax",
        "a key that is not text: {issues:?}"
    );

    for text in ["", "- id: a", "just words", "42"] {
        let issues = load(AssetKind::BusinessMetric, text).unwrap_err();
        assert_eq!(issues.len(), 1, "{text:?}: {issues:?}");
        assert_issue(&issues, "", "type");
    }
}

// scenario: P1-META-004
#[test]
fn a_value_outside_its_set_or_its_format_is_refused() {
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_total_fast",
        |document| {
            document["id"] = json!("TM-Paid");
            document["view"] = json!("claims overview");
            document["profile"]["freshness"] = json!("weekly");
            document["profile"]["role"] = json!("Primary");
            document["coverage"]["from"] = json!("2025-1-1");
            document["coverage"]["to"] = json!("31.12.2026");
            document["coverage"]["scope"]["Line"] = json!(["MOTOR"]);
            document["priority"] = json!(1.5);
            document["implements"]["version"] = json!("2");
            document["label"] = json!("  ");
        },
    );
    assert_issue(&issues, "/id", "format");
    assert_issue(&issues, "/view", "format");
    assert_issue(&issues, "/profile/freshness", "value");
    assert_issue(&issues, "/profile/role", "value");
    assert_issue(&issues, "/coverage/from", "format");
    assert_issue(&issues, "/coverage/to", "format");
    assert_issue(&issues, "/coverage/scope/Line", "format");
    assert_issue(&issues, "/priority", "type");
    assert_issue(&issues, "/implements/version", "type");
    assert_issue(&issues, "/label", "empty");
    assert_eq!(issues.len(), 10, "{issues:#?}");

    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_trailing_year",
        |document| {
            document["window"] = json!("a year");
        },
    );
    assert_issue(&issues, "/window", "format");
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_year_to_date",
        |document| {
            document["grain_to_date"] = json!("day");
        },
    );
    assert_issue(&issues, "/grain_to_date", "value");
}

// scenario: P1-META-005
#[test]
fn the_type_of_a_technical_metric_decides_its_keys() {
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_indemnity_severity",
        |document| {
            document["expr"] = json!("a / b");
            document["colour"] = json!("blue");
            document.as_object_mut().unwrap().remove("denominator");
        },
    );
    assert_issue(&issues, "/expr", "unknown_key");
    assert_issue(&issues, "/colour", "unknown_key");
    assert_issue(&issues, "", "required");
    let foreign = issues.iter().find(|issue| issue.path == "/expr").unwrap();
    assert_eq!(foreign.message, "`expr` is not a key of type `ratio`");
    assert_eq!(issues.len(), 3, "{issues:#?}");

    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_indemnity_severity",
        |document| {
            document["type"] = json!("median");
            document["view"] = json!(7);
        },
    );
    assert_issue(&issues, "/type", "value");
    assert_issue(&issues, "/view", "type");
    assert_eq!(
        issues.len(),
        2,
        "what a type decides is not judged without it: {issues:#?}"
    );

    let issues = issues_after(AssetKind::TechnicalMetric, "tm_paid_total", |document| {
        document.as_object_mut().unwrap().remove("type");
    });
    assert_issue(&issues, "", "required");

    let issues = issues_after(AssetKind::TechnicalMetric, "tm_paid_total", |document| {
        document["input"] = json!(["paid_total"]);
    });
    assert_issue(&issues, "/input", "type");
    assert!(
        issues[0].message.contains("Text or an object"),
        "{}",
        issues[0].message
    );

    let cumulative = |name| {
        let Asset::TechnicalMetric(metric) = load_value(
            AssetKind::TechnicalMetric,
            &example(AssetKind::TechnicalMetric, name),
        )
        .unwrap() else {
            panic!()
        };
        let Calculation::Cumulative { window, .. } = metric.calculation else {
            panic!()
        };
        window.unwrap()
    };
    assert_eq!(
        cumulative("tm_paid_year_to_date"),
        Window::ToDate(TimeUnit::Year)
    );
    let Window::Trailing(length) = cumulative("tm_paid_trailing_year") else {
        panic!()
    };
    assert_eq!((length.count, length.unit), (12, TimeUnit::Month));
}

// scenario: P1-META-006
#[test]
fn an_expression_is_arithmetic_on_names_and_nothing_else() {
    let name = |name: &str| Box::new(Expr::Name(name.to_owned()));
    let binary = |operation, left, right| Expr::Binary {
        operation,
        left,
        right,
    };
    assert_eq!(
        parse_expr("(paid - paid_prior) / paid_prior * 100").unwrap(),
        binary(
            Operation::Multiply,
            Box::new(binary(
                Operation::Divide,
                Box::new(binary(
                    Operation::Subtract,
                    name("paid"),
                    name("paid_prior")
                )),
                name("paid_prior"),
            )),
            Box::new(Expr::Number("100".to_owned())),
        )
    );
    assert_eq!(
        parse_expr("a + b * c").unwrap(),
        binary(
            Operation::Add,
            name("a"),
            Box::new(binary(Operation::Multiply, name("b"), name("c"))),
        )
    );
    assert_eq!(
        parse_expr("a - b - c").unwrap(),
        binary(
            Operation::Subtract,
            Box::new(binary(Operation::Subtract, name("a"), name("b"))),
            name("c"),
        )
    );
    assert_eq!(
        parse_expr("-a * 0.5").unwrap(),
        binary(
            Operation::Multiply,
            Box::new(Expr::Negate(name("a"))),
            Box::new(Expr::Number("0.5".to_owned())),
        )
    );
    assert_eq!(
        parse_expr(" a\n/ a ")
            .unwrap()
            .names()
            .into_iter()
            .collect::<Vec<_>>(),
        ["a"]
    );

    for (text, position) in [
        ("", 0),
        ("a +", 3),
        ("a b", 2),
        ("(a + b", 0),
        ("a + b)", 5),
        ("sum(a)", 3),
        ("nullif(a)", 6),
        ("nullif(a, 0)", 8),
        ("a / NULLIF(b, 0)", 4),
        ("a; drop table t", 1),
        ("a = b", 2),
        ("'a'", 0),
        ("a.b", 1),
        ("{a}", 0),
        ("1.", 2),
        ("1a", 1),
        ("a ** b", 3),
        ("A", 0),
    ] {
        let error = parse_expr(text).unwrap_err();
        assert_eq!(error.position, position, "`{text}`: {error}");
    }
    let deep = format!("{}a{}", "(".repeat(200), ")".repeat(200));
    assert!(parse_expr(&deep)
        .unwrap_err()
        .message
        .contains("nested too deeply"));
}

// scenario: P1-META-007
#[test]
fn a_derived_metric_names_its_inputs_and_uses_each() {
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_growth_annual",
        |document| {
            document["expr"] = json!("(paid - before) / paid");
        },
    );
    assert_issue(&issues, "/expr", "alias");
    assert_issue(&issues, "/inputs/1", "unused");
    assert_eq!(issues.len(), 2, "{issues:#?}");

    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_growth_annual",
        |document| {
            document["inputs"][1]
                .as_object_mut()
                .unwrap()
                .remove("alias");
            document["inputs"][0]
                .as_object_mut()
                .unwrap()
                .remove("alias");
            document["expr"] = json!("paid_total / paid_total");
        },
    );
    assert_issue(&issues, "/inputs/1", "unique");
    assert_eq!(issues.len(), 1, "{issues:#?}");

    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_growth_annual",
        |document| {
            document["expr"] = json!("paid / NULLIF(paid_prior, 0)");
        },
    );
    assert_issue(&issues, "/expr", "expr");
    assert!(
        issues[0].message.contains("at character 8"),
        "{}",
        issues[0].message
    );

    let Asset::TechnicalMetric(metric) = load_value(
        AssetKind::TechnicalMetric,
        &example(AssetKind::TechnicalMetric, "tm_paid_growth_annual"),
    )
    .unwrap() else {
        panic!()
    };
    let Calculation::Derived { parsed, inputs, .. } = &metric.calculation else {
        panic!()
    };
    assert_eq!(
        parsed
            .as_ref()
            .unwrap()
            .names()
            .into_iter()
            .collect::<Vec<_>>(),
        ["paid", "paid_prior"]
    );
    assert_eq!(inputs[1].alias(), "paid_prior");
    assert_eq!(inputs[1].offset_window.unwrap().unit, TimeUnit::Year);
    assert_eq!(metric.calculation.inputs().len(), 2);
    assert_eq!(metric.calculation.name(), "derived");
}

// scenario: P1-META-008
#[test]
fn what_one_key_requires_of_another_in_a_technical_metric() {
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_year_to_date",
        |document| {
            document["window"] = json!("1 year");
        },
    );
    assert_issue(&issues, "/grain_to_date", "window");
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_year_to_date",
        |document| {
            document.as_object_mut().unwrap().remove("grain_to_date");
        },
    );
    assert_issue(&issues, "", "window");
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_year_to_date",
        |document| {
            document["input"] = json!({ "name": "paid_total", "offset_window": "1 year" });
        },
    );
    assert_issue(&issues, "/input/offset_window", "window");

    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_total_fast",
        |document| {
            document["profile"]
                .as_object_mut()
                .unwrap()
                .remove("tolerance");
            document["coverage"]["to"] = json!("2024-12-31");
        },
    );
    assert_issue(&issues, "/profile", "tolerance");
    assert_issue(&issues, "/coverage/to", "coverage");
    let issues = issues_after(AssetKind::TechnicalMetric, "tm_paid_total", |document| {
        document["profile"]["tolerance"] = json!(0.01);
    });
    assert_issue(&issues, "/profile/tolerance", "tolerance");
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_paid_total_fast",
        |document| {
            document["profile"]["tolerance"] = json!(-0.1);
        },
    );
    assert_issue(&issues, "/profile/tolerance", "minimum");

    // What a deviation is from is the primary; the primary has none.
    let issues = issues_after(AssetKind::TechnicalMetric, "tm_paid_total", |document| {
        document["deviation"] = json!("Something else.");
    });
    assert_issue(&issues, "/deviation", "deviation");
    assert_eq!(issues.len(), 1, "{issues:#?}");
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_indemnity_severity_known_cause",
        |document| document["deviation"] = json!(" "),
    );
    assert_issue(&issues, "/deviation", "empty");

    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_indemnity_severity",
        |document| {
            document["numerator"]["filter"][0]["values"] = json!([]);
            document["denominator"] = json!({
                "name": "claim_count",
                "filter": [{ "member": "cause_cd", "operator": "notSet", "values": ["x"] }],
            });
        },
    );
    assert_issue(&issues, "/numerator/filter/0", "filter_values");
    assert_issue(&issues, "/denominator/filter/0/values", "filter_values");
    assert_eq!(issues.len(), 2, "{issues:#?}");
}

// scenario: P1-META-009
#[test]
fn a_dataset_is_consistent_in_itself() {
    let issues = issues_after(AssetKind::Dataset, "claim_payments", |document| {
        document["grain"] = json!(["payment_no"]);
        document["fields"][1]["name"] = json!("payment_id");
        document["measures"][2]["name"] = json!("paid_at");
        document["measures"][2]["expr"] = json!("paid_amount");
        document["measures"][4]["expr"] = json!("payee");
        document["measures"][0]
            .as_object_mut()
            .unwrap()
            .remove("expr");
        document["measures"][1]["filters"][0]["field"] = json!("kind");
        document["measures"][3]["additivity"] = json!("additive");
        document["measures"][5]["additivity"] = json!("additive");
        document["joins"][0]["on"][0]["field"] = json!("claim_no");
        document["joins"].as_array_mut().unwrap().push(json!({
            "to": "claims", "relationship": "one_to_one",
            "on": [{ "field": "payment_id", "to_field": "payment_id" }],
        }));
        document["joins"].as_array_mut().unwrap().push(json!({
            "to": "claim_payments", "relationship": "one_to_one",
            "on": [{ "field": "payment_id", "to_field": "payment_id" }],
        }));
        document["mandatory_filters"][0]["field"] = json!("deleted");
        document["mandatory_filters"][1]["values"] = json!(["x"]);
    });
    assert_issue(&issues, "/grain/0", "reference");
    assert_issue(&issues, "/fields/1/name", "unique");
    assert_issue(&issues, "/measures/2/name", "unique");
    assert_issue(&issues, "/measures/2/expr", "measure_expr");
    assert_issue(&issues, "/measures/0", "measure_expr");
    assert_issue(&issues, "/measures/4/expr", "reference");
    assert_issue(&issues, "/measures/1/filters/0/field", "reference");
    assert_issue(&issues, "/measures/3/additivity", "additivity");
    assert_issue(&issues, "/measures/5/additivity", "additivity");
    assert_issue(&issues, "/joins/0/on/0/field", "reference");
    assert_issue(&issues, "/joins/1/to", "unique");
    assert_issue(&issues, "/joins/2/to", "reference");
    assert_issue(&issues, "/mandatory_filters/0/field", "reference");
    assert_issue(&issues, "/mandatory_filters/1/values", "filter_values");
    // The join key `claim_id` went with the renamed field.
    assert_issue(&issues, "/joins/0/on/0/field", "reference");
    assert_eq!(issues.len(), 14, "{issues:#?}");

    let issues = issues_after(AssetKind::Dataset, "claims", |document| {
        document["joins"][0]["relationship"] = json!("many_to_many");
    });
    assert_issue(&issues, "/joins/0/relationship", "value");
}

// scenario: P1-META-010
#[test]
fn a_view_starts_at_one_root_and_names_each_member_once() {
    let issues = issues_after(AssetKind::View, "claims_overview", |document| {
        document["paths"][1]["path"] = json!("claims");
        document["paths"][1]["measures"] = json!(["payment_count"]);
        document["paths"][1]["fields"][0] = json!("paid_at");
        document["paths"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "path": "claim_payments" }));
    });
    assert_issue(&issues, "/paths/1/path", "root");
    assert_issue(&issues, "/paths/1/measures/0", "unique");
    assert_issue(&issues, "/paths/1/fields/0", "unique");
    // The path added is the last one.
    assert_issue(&issues, "/paths/4/path", "unique");
    assert_issue(&issues, "/paths/4", "takes_nothing");
    assert_eq!(issues.len(), 5, "{issues:#?}");

    let Asset::View(view) = load_value(
        AssetKind::View,
        &example(AssetKind::View, "claims_overview"),
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(
        view.paths[1].datasets().collect::<Vec<_>>(),
        ["claim_payments", "claims"]
    );
    assert_eq!(view.paths[1].fields[0].dimension, None);
    assert_eq!(
        view.paths[1].fields[1].dimension.as_deref(),
        Some("report_date")
    );
}

// scenario: P1-META-011
#[test]
fn a_dimension_says_where_its_values_are() {
    let issues = issues_after(AssetKind::Dimension, "line_of_business", |document| {
        document["master_data"] = json!("products/lines");
        document["values"][2]["value"] = json!("MOTOR");
        document["parent"] = json!("line_of_business");
    });
    assert_issue(&issues, "", "values");
    assert_issue(&issues, "/values/2/value", "unique");
    assert_issue(&issues, "/parent", "reference");
    assert_eq!(issues.len(), 3, "{issues:#?}");

    let issues = issues_after(AssetKind::Dimension, "region", |document| {
        document.as_object_mut().unwrap().remove("master_data");
    });
    assert_issue(&issues, "", "values");

    let issues = issues_after(AssetKind::Dimension, "accounting_date", |document| {
        document["values"] = json!([{ "value": "2024" }]);
        document["master_data"] = json!("calendar");
        document["data_type"] = json!("string");
    });
    assert_issue(&issues, "/values", "values");
    assert_issue(&issues, "/master_data", "values");
    assert_issue(&issues, "/data_type", "value");

    let issues = issues_after(AssetKind::Dimension, "policy", |document| {
        document["values"] = json!([{ "value": "1" }]);
        document["attributes"][1]["name"] = json!("policy_no");
    });
    assert_issue(&issues, "/values", "values");
    assert_issue(&issues, "/attributes/1/name", "unique");
}

fn pattern(pattern: &str, text: &str) -> bool {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local! {
        static COMPILED: RefCell<HashMap<String, regex::Regex>> = RefCell::new(HashMap::new());
    }
    COMPILED.with(|compiled| {
        compiled
            .borrow_mut()
            .entry(pattern.to_owned())
            .or_insert_with(|| regex::Regex::new(pattern).unwrap())
            .is_match(text)
    })
}

/// Whether `value` is allowed by `schema`, for the part of JSON Schema the
/// meta-model writes.
fn allowed(schema: &Value, value: &Value) -> bool {
    let schema = schema.as_object().unwrap();
    for (key, rule) in schema {
        let holds = match key.as_str() {
            "$schema" | "title" => true,
            "anyOf" => rule
                .as_array()
                .unwrap()
                .iter()
                .any(|one| allowed(one, value)),
            "oneOf" => {
                rule.as_array()
                    .unwrap()
                    .iter()
                    .filter(|one| allowed(one, value))
                    .count()
                    == 1
            }
            "const" => rule == value,
            "type" => match rule.as_str().unwrap() {
                "string" => value.is_string(),
                "integer" => value.as_i64().is_some(),
                "number" => value.is_number(),
                "boolean" => value.is_boolean(),
                "array" => value.is_array(),
                "object" => value.is_object(),
                other => panic!("type {other}"),
            },
            "enum" => rule.as_array().unwrap().contains(value),
            "pattern" => value
                .as_str()
                .is_none_or(|text| pattern(rule.as_str().unwrap(), text)),
            "minimum" => value
                .as_f64()
                .is_none_or(|number| number >= rule.as_f64().unwrap()),
            "minItems" => value
                .as_array()
                .is_none_or(|items| items.len() as u64 >= rule.as_u64().unwrap()),
            "items" => value
                .as_array()
                .is_none_or(|items| items.iter().all(|item| allowed(rule, item))),
            "required" => value.as_object().is_none_or(|entries| {
                rule.as_array()
                    .unwrap()
                    .iter()
                    .all(|key| entries.contains_key(key.as_str().unwrap()))
            }),
            "properties" => value.as_object().is_none_or(|entries| {
                rule.as_object()
                    .unwrap()
                    .iter()
                    .all(|(key, rule)| entries.get(key).is_none_or(|entry| allowed(rule, entry)))
            }),
            "propertyNames" => value.as_object().is_none_or(|entries| {
                entries
                    .keys()
                    .all(|key| allowed(rule, &Value::String(key.clone())))
            }),
            "additionalProperties" => value.as_object().is_none_or(|entries| {
                let stated = schema.get("properties").and_then(Value::as_object);
                entries
                    .iter()
                    .filter(|(key, _)| stated.is_none_or(|stated| !stated.contains_key(*key)))
                    .all(|(_, entry)| rule.as_bool().unwrap_or_else(|| allowed(rule, entry)))
            }),
            other => panic!("the test does not know the schema keyword `{other}`"),
        };
        if !holds {
            return false;
        }
    }
    true
}

/// Every document that differs from `document` in one place: a key removed,
/// a key added, a value replaced by one of another kind or another content.
fn variants(document: &Value) -> Vec<Value> {
    fn places(value: &Value, at: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
        out.push(at.clone());
        match value {
            Value::Object(entries) => {
                for (key, entry) in entries {
                    at.push(key.clone());
                    places(entry, at, out);
                    at.pop();
                }
            }
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    at.push(index.to_string());
                    places(item, at, out);
                    at.pop();
                }
            }
            _ => {}
        }
    }
    fn at<'a>(value: &'a mut Value, place: &[String]) -> &'a mut Value {
        place.iter().fold(value, |value, step| match value {
            Value::Array(items) => &mut items[step.parse::<usize>().unwrap()],
            other => &mut other[step.as_str()],
        })
    }
    let mut all = Vec::new();
    places(document, &mut Vec::new(), &mut all);
    let mut variants = Vec::new();
    for place in &all {
        let replacements = [
            json!(null),
            json!(true),
            json!(0),
            json!(-1),
            json!(1.5),
            json!(""),
            json!(" "),
            json!("Not a name!"),
            json!("some_name"),
            json!("1 year"),
            json!("2024-06-30"),
            json!([]),
            json!(["x"]),
            json!({}),
            json!({ "name": "x" }),
        ];
        for replacement in replacements {
            let mut variant = document.clone();
            *at(&mut variant, place) = replacement;
            variants.push(variant);
        }
        let mut variant = document.clone();
        if let Value::Object(entries) = at(&mut variant, place) {
            entries.insert("something_else".to_owned(), json!("x"));
            variants.push(variant);
        }
        if let Some((last, parent)) = place.split_last() {
            let mut variant = document.clone();
            if let Value::Object(entries) = at(&mut variant, parent) {
                entries.remove(last);
                variants.push(variant);
            }
        }
    }
    variants
}

/// The rules that are about the shape of a document; the JSON Schema states
/// these and no others.
const SHAPE_RULES: [&str; 8] = [
    "type",
    "required",
    "unknown_key",
    "value",
    "format",
    "empty",
    "minimum",
    "min_items",
];

// scenario: P1-META-012
#[test]
fn the_json_schema_allows_exactly_the_structure_loading_allows() {
    let mut compared = 0;
    let mut refused = 0;
    for kind in AssetKind::ALL {
        let schema = json_schema(kind);
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        for (of, file, text) in examples() {
            if of != kind {
                continue;
            }
            let document: Value = serde_norway::from_str(&text).unwrap();
            assert!(
                allowed(&schema, &document),
                "{file} is not allowed by its schema"
            );
            for variant in variants(&document) {
                let issues = load_value(kind, &variant).err().unwrap_or_default();
                assert!(
                    issues.iter().all(|issue| issue.rule != "internal"),
                    "{file}: {issues:?} for {variant}"
                );
                let shape_fault = issues
                    .iter()
                    .any(|issue| SHAPE_RULES.contains(&issue.rule.as_str()));
                assert_eq!(
                    allowed(&schema, &variant),
                    !shape_fault,
                    "{file}: the schema and loading disagree on {variant}; issues {issues:?}"
                );
                compared += 1;
                refused += usize::from(shape_fault);
            }
        }
    }
    // The comparison is of something: many documents, both verdicts.
    assert!(compared > 5000, "{compared}");
    assert!(
        refused > 2000 && compared - refused > 300,
        "{refused} of {compared}"
    );
}

// scenario: P1-META-012
#[test]
fn the_json_schema_is_closed_everywhere() {
    fn objects(schema: &Value, out: &mut Vec<Value>) {
        match schema {
            Value::Object(entries) => {
                if entries.get("type") == Some(&json!("object")) {
                    out.push(schema.clone());
                }
                entries.values().for_each(|entry| objects(entry, out));
            }
            Value::Array(items) => items.iter().for_each(|item| objects(item, out)),
            _ => {}
        }
    }
    for kind in AssetKind::ALL {
        let mut found = Vec::new();
        objects(&json_schema(kind), &mut found);
        assert!(!found.is_empty());
        for object in found {
            let open = object
                .get("additionalProperties")
                .is_none_or(|rule| rule == &json!(true));
            assert!(
                !open,
                "{kind:?}: an object of the schema takes any key: {object}"
            );
        }
    }
    let technical = json_schema(AssetKind::TechnicalMetric);
    let types: Vec<&Value> = technical["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| &case["properties"]["type"]["const"])
        .collect();
    assert_eq!(types, ["simple", "ratio", "derived", "cumulative"]);
}

// scenario: P1-META-014
#[test]
fn a_filter_has_the_operators_of_the_kernel() {
    let all = [
        Operator::Equals,
        Operator::NotEquals,
        Operator::Contains,
        Operator::NotContains,
        Operator::StartsWith,
        Operator::NotStartsWith,
        Operator::EndsWith,
        Operator::NotEndsWith,
        Operator::Gt,
        Operator::Gte,
        Operator::Lt,
        Operator::Lte,
        Operator::Set,
        Operator::NotSet,
        Operator::InDateRange,
        Operator::NotInDateRange,
        Operator::BeforeDate,
        Operator::BeforeOrOnDate,
        Operator::AfterDate,
        Operator::AfterOrOnDate,
    ];
    // An operator added to the kernel does not compile here until it is listed.
    for operator in all {
        match operator {
            Operator::Equals
            | Operator::NotEquals
            | Operator::Contains
            | Operator::NotContains
            | Operator::StartsWith
            | Operator::NotStartsWith
            | Operator::EndsWith
            | Operator::NotEndsWith
            | Operator::Gt
            | Operator::Gte
            | Operator::Lt
            | Operator::Lte
            | Operator::Set
            | Operator::NotSet
            | Operator::InDateRange
            | Operator::NotInDateRange
            | Operator::BeforeDate
            | Operator::BeforeOrOnDate
            | Operator::AfterDate
            | Operator::AfterOrOnDate => {}
        }
    }
    let schema = json_schema(AssetKind::TechnicalMetric);
    let stated = schema["oneOf"][0]["properties"]["input"]["anyOf"][1]["properties"]["filter"]
        ["items"]["properties"]["operator"]["enum"]
        .as_array()
        .unwrap()
        .clone();
    let kernel: Vec<Value> = all
        .iter()
        .map(|operator| serde_json::to_value(operator).unwrap())
        .collect();
    assert_eq!(stated, kernel);

    for operator in all {
        let word = serde_json::to_value(operator).unwrap();
        let values = if matches!(operator, Operator::Set | Operator::NotSet) {
            json!([])
        } else {
            json!(["1"])
        };
        let mut document = example(AssetKind::TechnicalMetric, "tm_paid_total");
        document["input"] = json!({
            "name": "paid_total",
            "filter": [{ "member": "payment_type", "operator": word, "values": values }],
        });
        let Asset::TechnicalMetric(metric) =
            load_value(AssetKind::TechnicalMetric, &document).unwrap()
        else {
            panic!()
        };
        assert_eq!(metric.calculation.inputs()[0].filter[0].operator, operator);
    }
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_indemnity_severity",
        |document| {
            document["numerator"]["filter"][0]["operator"] = json!("in");
        },
    );
    assert_issue(&issues, "/numerator/filter/0/operator", "value");
}

// scenario: P1-META-015
#[test]
fn a_baseline_holds_expected_values_by_period_and_slice() {
    let Asset::Baseline(baseline) = load_value(
        AssetKind::Baseline,
        &example(AssetKind::Baseline, "finance_monthly_2026"),
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(baseline.metric, "indemnity_severity");
    assert_eq!(
        baseline.source,
        "Finance monthly report, first quarter of 2026"
    );
    assert_eq!(baseline.rows.len(), 3);
    assert_eq!(
        (
            baseline.rows[0].period.from.as_str(),
            baseline.rows[0].period.to.as_str()
        ),
        ("2026-01-01", "2026-03-31")
    );
    assert_eq!(baseline.rows[0].slice["line_of_business"], "MOTOR");
    assert_eq!(baseline.rows[1].value, 300.5);
    assert_eq!(AssetKind::Baseline.directory(), "baselines");

    let issues = issues_after(AssetKind::Baseline, "finance_monthly_2026", |document| {
        document["rows"][0]["period"]["to"] = json!("2025-12-31");
        document["rows"][1]["where"] = json!({ "line_of_business": "MOTOR" });
        document["rows"][1]["period"] = json!({ "from": "2026-01-01", "to": "2025-12-31" });
    });
    assert_issue(&issues, "/rows/0/period/to", "period");
    assert_issue(&issues, "/rows/1/period/to", "period");
    assert_issue(&issues, "/rows/1", "unique");
    assert_eq!(issues.len(), 3, "{issues:#?}");

    let issues = issues_after(AssetKind::Baseline, "finance_monthly_2026", |document| {
        document["rows"][0]["value"] = json!("2250");
        document["rows"][0]["period"] = json!(["2026-01-01", "2026-03-31"]);
        document["rows"][1]["where"] = json!({ "Line": "MOTOR", "line_of_business": ["MOTOR"] });
        document["rows"][2]["period"]["from"] = json!("2026-1-1");
        document["rows"][2]["tolerance"] = json!(0.1);
        document["metric"] = json!("Indemnity severity");
        document.as_object_mut().unwrap().remove("source");
    });
    assert_issue(&issues, "/rows/0/value", "type");
    assert_issue(&issues, "/rows/0/period", "type");
    assert_issue(&issues, "/rows/1/where/Line", "format");
    assert_issue(&issues, "/rows/1/where/line_of_business", "type");
    assert_issue(&issues, "/rows/2/period/from", "format");
    assert_issue(&issues, "/rows/2/tolerance", "unknown_key");
    assert_issue(&issues, "/metric", "format");
    assert_issue(&issues, "", "required");
    assert_eq!(issues.len(), 8, "{issues:#?}");

    let issues = issues_after(AssetKind::Baseline, "finance_monthly_2026", |document| {
        document["rows"] = json!([]);
    });
    assert_issue(&issues, "/rows", "min_items");

    // What a technical metric names is an id, not a description.
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_indemnity_severity",
        |document| {
            document["baseline"]["source"] = json!("Finance monthly report");
        },
    );
    assert_issue(&issues, "/baseline/source", "format");
}

// scenario: P1-META-016
#[test]
fn an_input_of_a_calculation_may_count_as_zero_and_nothing_else_may() {
    // Written on an input of a derived metric and on a numerator.
    let net = load_value(
        AssetKind::TechnicalMetric,
        &example(AssetKind::TechnicalMetric, "tm_paid_net_of_expenses"),
    )
    .unwrap();
    let Asset::TechnicalMetric(net) = net else {
        panic!("a technical metric");
    };
    let inputs = net.calculation.inputs();
    assert!(!inputs[0].fills_nulls, "what is not said is not so");
    assert!(inputs[1].fills_nulls);
    let per_claim = load_value(
        AssetKind::TechnicalMetric,
        &example(AssetKind::TechnicalMetric, "tm_expenses_per_claim"),
    )
    .unwrap();
    let Asset::TechnicalMetric(per_claim) = per_claim else {
        panic!("a technical metric");
    };
    let inputs = per_claim.calculation.inputs();
    assert!(inputs[0].fills_nulls && !inputs[1].fills_nulls);

    // Zero is the only value there is.
    for (value, rule) in [
        (json!(1), "value"),
        (json!(-1), "value"),
        (json!(0.5), "value"),
        (json!("0"), "type"),
        (json!(true), "type"),
    ] {
        let issues = issues_after(
            AssetKind::TechnicalMetric,
            "tm_paid_net_of_expenses",
            |document| document["inputs"][1]["fill_nulls_with"] = value.clone(),
        );
        assert_issue(&issues, "/inputs/1/fill_nulls_with", rule);
        assert_eq!(issues.len(), 1, "{value}: {issues:#?}");
    }

    // A denominator has no such key: a ratio over nothing has no value.
    let issues = issues_after(
        AssetKind::TechnicalMetric,
        "tm_expenses_per_claim",
        |document| {
            document["denominator"] = json!({ "name": "claim_count", "fill_nulls_with": 0 });
        },
    );
    assert_issue(&issues, "/denominator/fill_nulls_with", "unknown_key");
    assert_eq!(issues.len(), 1, "{issues:#?}");
    // Nor has a metric that is its input, simple or accumulated: there is no
    // calculation for a zero to keep.
    for name in ["tm_paid_total", "tm_paid_year_to_date"] {
        let issues = issues_after(AssetKind::TechnicalMetric, name, |document| {
            document["input"] = json!({ "name": "paid_total", "fill_nulls_with": 0 });
        });
        assert_issue(&issues, "/input/fill_nulls_with", "unknown_key");
        assert_eq!(issues.len(), 1, "{name}: {issues:#?}");
    }
}

// scenario: P1-META-017
#[test]
fn a_one_to_many_join_loads_and_the_schema_allows_it() {
    let mut document = example(AssetKind::Dataset, "claims");
    document["joins"][0]["relationship"] = json!("one_to_many");

    let asset = load_value(AssetKind::Dataset, &document).expect("the dataset loads");
    let Asset::Dataset(dataset) = &asset else {
        panic!("a dataset")
    };
    assert_eq!(dataset.joins[0].relationship, Relationship::OneToMany);
    assert_eq!(dataset.joins[0].to, "policies");

    // The same document as JSON, and as the schema says it may be written.
    let text = serde_json::to_string(&document).unwrap();
    assert_eq!(load(AssetKind::Dataset, &text), Ok(asset));
    assert!(allowed(&json_schema(AssetKind::Dataset), &document));
    // A relationship outside the three is still a word outside its set.
    document["joins"][0]["relationship"] = json!("many_to_many");
    assert!(!allowed(&json_schema(AssetKind::Dataset), &document));
}
