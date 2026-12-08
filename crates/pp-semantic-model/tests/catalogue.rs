//! The second tier: assets taken together.

use std::path::Path;

use pp_semantic_model::{
    load_value, Additivity, Asset, AssetKind, Catalogue, DifferenceKind, Finding,
};
use serde_json::{json, Value};

/// The example documents: kind, id, document.
fn documents() -> Vec<(AssetKind, String, Value)> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
    let mut documents = Vec::new();
    for kind in AssetKind::ALL {
        let mut files: Vec<_> = std::fs::read_dir(assets.join(kind.directory()))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        files.sort();
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            let id = file.file_stem().unwrap().to_string_lossy().into_owned();
            documents.push((kind, id, serde_norway::from_str(&text).unwrap()));
        }
    }
    documents
}

fn catalogue_of(documents: &[(AssetKind, String, Value)]) -> Catalogue {
    Catalogue::new(documents.iter().map(|(kind, id, document)| {
        load_value(*kind, document).unwrap_or_else(|issues| panic!("{id}: {issues:#?}"))
    }))
}

/// The findings of the examples after `change` was applied to the document
/// of each asset named.
/// A change to the document of one example.
type Change<'a> = (AssetKind, &'a str, &'a dyn Fn(&mut Value));

fn findings_after(changes: &[Change<'_>]) -> Vec<Finding> {
    let mut documents = documents();
    for (kind, id, change) in changes {
        let document = documents
            .iter_mut()
            .find(|(of, name, _)| of == kind && name == id)
            .unwrap_or_else(|| panic!("no example {id}"));
        change(&mut document.2);
    }
    catalogue_of(&documents).check()
}

#[track_caller]
fn assert_finding(findings: &[Finding], id: &str, path: &str, rule: &str) {
    assert!(
        findings.iter().any(|finding| finding.id == id
            && finding.issue.path == path
            && finding.issue.rule == rule),
        "no finding `{rule}` at `{id}{path}` in {findings:#?}"
    );
}

const DIMENSION: AssetKind = AssetKind::Dimension;
const DATASET: AssetKind = AssetKind::Dataset;
const VIEW: AssetKind = AssetKind::View;
const BUSINESS: AssetKind = AssetKind::BusinessMetric;
const TECHNICAL: AssetKind = AssetKind::TechnicalMetric;
const BASELINE: AssetKind = AssetKind::Baseline;

// scenario: P1-CAT-001
#[test]
fn the_examples_are_one_consistent_catalogue() {
    let catalogue = catalogue_of(&documents());
    assert_eq!(
        catalogue.check(),
        [],
        "the examples resolve among themselves"
    );

    let view = catalogue.view("claims_overview").unwrap();
    let members = catalogue.view_members(view);
    assert_eq!(
        members.measures.keys().copied().collect::<Vec<_>>(),
        [
            "claim_count",
            "indemnity_paid",
            "paid_total",
            "payment_count"
        ]
    );
    let claim_count = &members.measures["claim_count"];
    assert_eq!(claim_count.dataset.id, "claims");
    assert_eq!(claim_count.path, "claim_payments.claims");
    assert_eq!(claim_count.measure.additivity, Additivity::Additive);
    assert_eq!(
        members.fields.keys().copied().collect::<Vec<_>>(),
        [
            "cause_cd",
            "line_of_business",
            "paid_at",
            "payment_type",
            "region_cd",
            "reported_at"
        ]
    );
    // What the dataset says a field stands for, and what the view says instead.
    assert_eq!(members.fields["paid_at"].dimension, Some("accounting_date"));
    assert_eq!(members.fields["reported_at"].dimension, Some("report_date"));
    assert_eq!(members.fields["cause_cd"].dimension, None);
    assert_eq!(members.fields["line_of_business"].dataset.id, "products");
    assert_eq!(
        members.fields["line_of_business"].path,
        "claim_payments.claims.policies.products"
    );

    assert!(catalogue.dimension("region").is_some());
    assert!(catalogue.dataset("claims").is_some());
    assert_eq!(
        catalogue
            .business_metric("indemnity_severity")
            .unwrap()
            .version,
        2
    );
    assert_eq!(
        catalogue.technical_metric("tm_paid_total").unwrap().view,
        "claims_overview"
    );
    let implementations: Vec<_> = catalogue
        .implementations("paid_total")
        .iter()
        .map(|metric| metric.id.as_str())
        .collect();
    assert_eq!(implementations, ["tm_paid_total", "tm_paid_total_fast"]);
    assert!(catalogue.implementations("nothing").is_empty());
}

// scenario: P1-CAT-002
#[test]
fn an_asset_given_twice_is_reported_and_the_first_kept() {
    let mut documents = documents();
    let mut second = documents
        .iter()
        .find(|(kind, id, _)| *kind == BUSINESS && id == "paid_total")
        .unwrap()
        .clone();
    second.2["definition"] = json!("Another definition.");
    documents.push(second);
    // A dimension may have the id a metric has; kinds do not share names.
    let mut dimension = documents
        .iter()
        .find(|(kind, id, _)| *kind == DIMENSION && id == "country")
        .unwrap()
        .clone();
    dimension.2["id"] = json!("paid_total");
    documents.push(dimension);

    let catalogue = catalogue_of(&documents);
    let findings = catalogue.check();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_finding(&findings, "paid_total", "", "repeated");
    assert_eq!(findings[0].kind, BUSINESS);
    assert_eq!(
        catalogue.business_metric("paid_total").unwrap().definition,
        "Everything paid on claims in the period."
    );
    assert!(catalogue.dimension("paid_total").is_some());
    assert_eq!(
        findings[0].to_string(),
        "metrics/paid_total /: There are two assets `paid_total` in `metrics` [repeated]"
    );
}

// scenario: P1-CAT-003
#[test]
fn a_dimension_named_by_another_asset_exists_and_fits() {
    let findings = findings_after(&[
        (DIMENSION, "region", &|d| d["parent"] = json!("continent")),
        (DIMENSION, "country", &|d| {
            d["parent"] = json!("line_of_business")
        }),
        (DIMENSION, "line_of_business", &|d| {
            d["parent"] = json!("country")
        }),
        (DATASET, "policies", &|d| {
            d["fields"][2]["dimension"] = json!("territory")
        }),
        (DATASET, "products", &|d| {
            d["fields"][1]["dimension"] = json!("accounting_date")
        }),
    ]);
    assert_finding(&findings, "region", "/parent", "unresolved");
    assert_finding(&findings, "country", "/parent", "cycle");
    assert_finding(&findings, "line_of_business", "/parent", "cycle");
    assert_finding(&findings, "policies", "/fields/2/dimension", "unresolved");
    assert_finding(
        &findings,
        "products",
        "/fields/1/dimension",
        "type_mismatch",
    );
    let mismatch = findings
        .iter()
        .find(|finding| finding.issue.rule == "type_mismatch")
        .unwrap();
    assert_eq!(
        mismatch.issue.message,
        "The field `line_of_business` is string and the dimension `accounting_date` is time"
    );
    // What follows from the field that now stands for another dimension: the
    // view reaches that one twice, and a scope names one the view lost.
    assert_finding(
        &findings,
        "claims_overview",
        "/paths/3/fields/0",
        "dimension_twice",
    );
    assert_finding(
        &findings,
        "tm_paid_total_fast",
        "/coverage/scope/line_of_business",
        "scope",
    );
    // And a baseline that is sliced by it can no longer be asked of the view.
    assert_finding(
        &findings,
        "tm_indemnity_severity",
        "/baseline/source",
        "scope",
    );
    assert_eq!(findings.len(), 8, "{findings:#?}");

    // A parent that leads into a cycle without being part of it is not in a cycle.
    let findings = findings_after(&[
        (DIMENSION, "country", &|d| {
            d["parent"] = json!("line_of_business")
        }),
        (DIMENSION, "line_of_business", &|d| {
            d["parent"] = json!("country")
        }),
    ]);
    assert_eq!(
        findings.len(),
        2,
        "region points into the cycle: {findings:#?}"
    );
}

// scenario: P1-CAT-004
#[test]
fn a_join_goes_to_a_dataset_that_has_the_key() {
    let findings = findings_after(&[
        (DATASET, "claims", &|d| {
            d["joins"][0]["to"] = json!("contracts")
        }),
        (DATASET, "claim_payments", &|d| {
            d["joins"][0]["on"][0]["to_field"] = json!("claim_no")
        }),
        (DATASET, "policies", &|d| {
            d["joins"][0]["on"] = json!([{ "field": "policy_id", "to_field": "product_cd" }]);
        }),
    ]);
    assert_finding(&findings, "claims", "/joins/0/to", "unresolved");
    assert_finding(
        &findings,
        "claim_payments",
        "/joins/0/on/0/to_field",
        "unresolved",
    );
    assert_finding(&findings, "policies", "/joins/0/on/0", "type_mismatch");
    // The view walked the join that is gone.
    assert_finding(&findings, "claims_overview", "/paths/2/path", "join");
    assert_finding(&findings, "claims_overview", "/paths/3/path", "join");
    let rest: Vec<_> = findings
        .iter()
        .filter(|finding| finding.kind != DATASET && finding.kind != VIEW)
        .collect();
    assert!(
        rest.iter().all(|finding| finding.issue.rule == "scope"),
        "what else follows is the scope that lost its field: {rest:#?}"
    );
}

// scenario: P1-CAT-005
#[test]
fn a_view_walks_joins_that_exist_and_takes_in_what_is_there() {
    let findings = findings_after(&[(VIEW, "claims_overview", &|d| {
        d["paths"][1]["measures"] = json!(["claim_total"]);
        d["paths"][1]["fields"][0] = json!("cause_code");
        d["paths"][1]["fields"][1]["dimension"] = json!("notification_date");
        d["paths"][2]["path"] = json!("claim_payments.policies");
        d["paths"][3]["path"] = json!("claim_payments.claims.policies.catalogue");
        d["paths"][0]["fields"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "name": "payment_id", "dimension": "accounting_date" }));
    })]);
    let view: Vec<_> = findings
        .iter()
        .filter(|finding| finding.kind == VIEW)
        .cloned()
        .collect();
    assert_finding(
        &view,
        "claims_overview",
        "/paths/1/measures/0",
        "unresolved",
    );
    assert_finding(&view, "claims_overview", "/paths/1/fields/0", "unresolved");
    assert_finding(
        &view,
        "claims_overview",
        "/paths/1/fields/1/dimension",
        "unresolved",
    );
    assert_finding(&view, "claims_overview", "/paths/2/path", "join");
    assert_finding(&view, "claims_overview", "/paths/3/path", "join");
    // A number is not a day, and the dimension already has `paid_at`.
    assert_finding(
        &view,
        "claims_overview",
        "/paths/0/fields/2/dimension",
        "type_mismatch",
    );
    assert_finding(
        &view,
        "claims_overview",
        "/paths/0/fields/2",
        "dimension_twice",
    );
    assert_eq!(view.len(), 7, "{view:#?}");
    let join = view
        .iter()
        .find(|finding| finding.issue.path == "/paths/2/path")
        .unwrap();
    assert_eq!(
        join.issue.message,
        "`claim_payments` has no join to `policies`"
    );

    let findings = findings_after(&[(VIEW, "claims_overview", &|d| {
        d["root"] = json!("payments");
        d["paths"] =
            json!([{ "path": "payments", "measures": ["paid_total"], "fields": ["paid_at"] }]);
    })]);
    let view: Vec<_> = findings
        .iter()
        .filter(|finding| finding.kind == VIEW)
        .collect();
    assert_eq!(
        view.len(),
        1,
        "a view without its root is reported once: {view:#?}"
    );
    assert_eq!(
        (view[0].issue.path.as_str(), view[0].issue.rule.as_str()),
        ("/root", "unresolved")
    );
}

// scenario: P1-CAT-006
#[test]
fn a_technical_metric_names_what_its_view_and_the_dictionary_have() {
    let findings = findings_after(&[
        (TECHNICAL, "tm_indemnity_severity", &|d| {
            d["implements"]["version"] = json!(1);
            d["numerator"]["name"] = json!("paid_sum");
            d["numerator"]["filter"][0]["member"] = json!("payment_kind");
            d["agg_time_dimension"] = json!("payment_type");
        }),
        (TECHNICAL, "tm_expense_share", &|d| {
            d["implements"]["metric"] = json!("expense_ratio");
            d["agg_time_dimension"] = json!("booked_at");
        }),
        (TECHNICAL, "tm_paid_year_to_date", &|d| {
            d["view"] = json!("payments_overview")
        }),
    ]);
    assert_finding(
        &findings,
        "tm_indemnity_severity",
        "/implements/version",
        "version",
    );
    assert_finding(
        &findings,
        "tm_indemnity_severity",
        "/numerator",
        "unresolved",
    );
    assert_finding(
        &findings,
        "tm_indemnity_severity",
        "/numerator/filter/0/member",
        "unresolved",
    );
    assert_finding(
        &findings,
        "tm_indemnity_severity",
        "/agg_time_dimension",
        "not_time",
    );
    assert_finding(
        &findings,
        "tm_expense_share",
        "/implements/metric",
        "unresolved",
    );
    assert_finding(
        &findings,
        "tm_expense_share",
        "/agg_time_dimension",
        "unresolved",
    );
    assert_finding(&findings, "tm_paid_year_to_date", "/view", "unresolved");
    assert_eq!(findings.len(), 7, "{findings:#?}");
    let version = findings
        .iter()
        .find(|finding| finding.issue.rule == "version")
        .unwrap();
    assert!(
        version.issue.message.starts_with(
            "This implements version 1 of `indemnity_severity`, which is at version 2"
        ),
        "{}",
        version.issue.message
    );
}

// scenario: P1-CAT-007
#[test]
fn a_technical_metric_built_on_another() {
    // The example is built on `tm_paid_total` and resolves.
    let catalogue = catalogue_of(&documents());
    let built = catalogue.technical_metric("tm_paid_per_claim").unwrap();
    assert_eq!(built.calculation.inputs()[0].name, "tm_paid_total");

    let findings = findings_after(&[
        // Itself, and round by way of another.
        (TECHNICAL, "tm_paid_total", &|d| {
            d["input"] = json!("tm_paid_per_claim")
        }),
        (TECHNICAL, "tm_expenses_prior_year", &|d| {
            d["input"] = json!({ "name": "tm_expenses_prior_year" });
        }),
    ]);
    assert_finding(&findings, "tm_paid_total", "/input", "cycle");
    assert_finding(&findings, "tm_paid_per_claim", "/inputs/0", "cycle");
    assert_finding(&findings, "tm_expenses_prior_year", "/input", "cycle");
    assert_eq!(findings.len(), 3, "{findings:#?}");

    let mut documents = documents();
    // A second view, a metric on it, and a metric named as a measure is.
    let mut view = documents
        .iter()
        .find(|(kind, _, _)| *kind == VIEW)
        .unwrap()
        .clone();
    view.2["id"] = json!("payments_only");
    view.2["paths"] =
        json!([{ "path": "claim_payments", "measures": ["paid_total"], "fields": ["paid_at"] }]);
    documents.push((VIEW, "payments_only".to_owned(), view.2));
    for (kind, id, document) in &mut documents {
        if *kind != TECHNICAL {
            continue;
        }
        match id.as_str() {
            "tm_paid_total" => document["view"] = json!("payments_only"),
            "tm_paid_year_to_date" => document["id"] = json!("claim_count"),
            _ => {}
        }
    }
    let findings = catalogue_of(&documents).check();
    assert_finding(&findings, "tm_paid_per_claim", "/inputs/0", "other_view");
    // `claim_count` is now a measure of the view and a technical metric.
    assert_finding(&findings, "claim_count", "/id", "ambiguous");
    assert_finding(
        &findings,
        "tm_indemnity_severity",
        "/denominator",
        "ambiguous",
    );
    assert_finding(&findings, "tm_paid_per_claim", "/inputs/1", "ambiguous");
    let rules: Vec<_> = findings
        .iter()
        .map(|finding| finding.issue.rule.as_str())
        .collect();
    assert!(
        rules
            .iter()
            .all(|rule| ["other_view", "ambiguous"].contains(rule)),
        "{findings:#?}"
    );
}

// scenario: P1-CAT-008
#[test]
fn what_cannot_be_summed_over_time_is_not_accumulated() {
    let findings = findings_after(&[(VIEW, "claims_overview", &|d| {
        d["paths"][0]["measures"] = json!([
            "paid_total",
            "indemnity_paid",
            "payment_count",
            "payee_count"
        ]);
    })]);
    assert_eq!(findings, [], "taking a measure in is not using it");

    let with_payee_count = |d: &mut Value| {
        d["paths"][0]["measures"] = json!([
            "paid_total",
            "indemnity_paid",
            "payment_count",
            "payee_count"
        ]);
    };
    let findings = findings_after(&[
        (VIEW, "claims_overview", &with_payee_count),
        (TECHNICAL, "tm_paid_year_to_date", &|d| {
            d["input"] = json!("payee_count")
        }),
        // Through a technical metric of one input, the answer is its input's.
        (TECHNICAL, "tm_paid_total", &|d| {
            d["input"] = json!("payee_count")
        }),
        (TECHNICAL, "tm_paid_trailing_year", &|d| {
            d["input"] = json!("tm_paid_total")
        }),
        // The other implementation of the same business metric follows its primary.
        (TECHNICAL, "tm_paid_total_fast", &|d| {
            d["input"] = json!("payee_count")
        }),
    ]);
    assert_finding(&findings, "tm_paid_year_to_date", "/input", "not_additive");
    assert_finding(&findings, "tm_paid_trailing_year", "/input", "not_additive");
    assert_eq!(findings.len(), 2, "{findings:#?}");

    // Anything calculated cannot be summed; a simple metric on an additive measure can.
    let findings = findings_after(&[
        (TECHNICAL, "tm_paid_year_to_date", &|d| {
            d["input"] = json!("tm_expense_share")
        }),
        (TECHNICAL, "tm_paid_trailing_year", &|d| {
            d["input"] = json!("tm_paid_total")
        }),
    ]);
    assert_finding(&findings, "tm_paid_year_to_date", "/input", "not_additive");
    assert_eq!(findings.len(), 1, "{findings:#?}");
}

// scenario: P1-CAT-009
#[test]
fn the_scope_of_coverage_names_dimensions_and_values_the_view_has() {
    let findings = findings_after(&[(TECHNICAL, "tm_paid_total_fast", &|d| {
        d["coverage"]["scope"] = json!({
            "line_of_business": ["MOTOR", "MARINE"],
            "country": ["XX"],
            "channel": ["DIRECT"],
            "region": ["anything"],
        });
    })]);
    assert_finding(
        &findings,
        "tm_paid_total_fast",
        "/coverage/scope/line_of_business/1",
        "scope",
    );
    // A dimension the view has no field for; its values are not listed, so they are not judged.
    assert_finding(
        &findings,
        "tm_paid_total_fast",
        "/coverage/scope/country",
        "scope",
    );
    assert_finding(
        &findings,
        "tm_paid_total_fast",
        "/coverage/scope/channel",
        "unresolved",
    );
    assert_eq!(findings.len(), 3, "{findings:#?}");
}

// scenario: P1-CAT-010
#[test]
fn several_implementations_of_one_business_metric() {
    let findings = findings_after(&[(TECHNICAL, "tm_paid_total_fast", &|d| {
        d["profile"]["role"] = json!("primary");
        d["priority"] = json!(0);
    })]);
    assert_finding(&findings, "tm_paid_total_fast", "/profile/role", "primary");
    assert_finding(&findings, "tm_paid_total_fast", "/priority", "priority");
    assert_eq!(findings.len(), 2, "{findings:#?}");
    assert_eq!(
        findings[0].issue.message,
        "`tm_paid_total` is already the primary implementation of `paid_total`"
    );

    // The same priority is fine where the two cannot hold the same data:
    // periods that do not meet, or a dimension that keeps them apart.
    let apart_in_time: [Change<'_>; 2] = [
        (TECHNICAL, "tm_paid_total", &|d| {
            d["coverage"] = json!({ "to": "2024-12-31" })
        }),
        (TECHNICAL, "tm_paid_total_fast", &|d| {
            d["priority"] = json!(0)
        }),
    ];
    assert_eq!(findings_after(&apart_in_time), []);
    let touching: [Change<'_>; 2] = [
        (TECHNICAL, "tm_paid_total", &|d| {
            d["coverage"] = json!({ "to": "2025-01-01" })
        }),
        (TECHNICAL, "tm_paid_total_fast", &|d| {
            d["priority"] = json!(0)
        }),
    ];
    assert_finding(
        &findings_after(&touching),
        "tm_paid_total_fast",
        "/priority",
        "priority",
    );
    let apart_in_scope: [Change<'_>; 2] = [
        (TECHNICAL, "tm_paid_total", &|d| {
            d["coverage"] = json!({ "scope": { "line_of_business": ["LIABILITY"] } });
        }),
        (TECHNICAL, "tm_paid_total_fast", &|d| {
            d["priority"] = json!(0)
        }),
    ];
    assert_eq!(findings_after(&apart_in_scope), []);
    // A deprecated implementation serves nothing and is not compared.
    let deprecated: [Change<'_>; 1] = [(TECHNICAL, "tm_paid_total_fast", &|d| {
        d["priority"] = json!(0);
        d["profile"]["role"] = json!("deprecated");
    })];
    assert_eq!(findings_after(&deprecated), []);
}

// scenario: P1-CAT-011
#[test]
fn two_business_metrics_are_not_called_the_same() {
    let findings = findings_after(&[
        (BUSINESS, "paid_total", &|d| {
            d["name"] = json!(" indemnity SEVERITY ")
        }),
        (BUSINESS, "paid_per_claim", &|d| {
            d["synonyms"] = json!(["Average indemnity per claim", "Paid per claim"]);
        }),
    ]);
    assert_finding(&findings, "paid_total", "/name", "same_name");
    assert_finding(&findings, "paid_per_claim", "/synonyms/0", "same_name");
    assert_eq!(
        findings.len(),
        2,
        "a metric may repeat its own name: {findings:#?}"
    );
    assert_eq!(
        findings[0].issue.message,
        "The metric `indemnity_severity` is also called `Average indemnity per claim`"
    );
}

// scenario: P1-CAT-012
#[test]
fn everything_is_reported_at_once_in_one_order() {
    let changes: [Change<'_>; 6] = [
        (TECHNICAL, "tm_paid_total", &|d| {
            d["view"] = json!("nowhere")
        }),
        (BASELINE, "finance_monthly_2026", &|d| {
            d["rows"][0]["where"] = json!({ "channel": "DIRECT" })
        }),
        (DIMENSION, "region", &|d| d["parent"] = json!("continent")),
        (BUSINESS, "paid_total", &|d| {
            d["name"] = json!("Indemnity severity")
        }),
        (DATASET, "claims", &|d| {
            d["fields"][1]["dimension"] = json!("contract")
        }),
        (VIEW, "claims_overview", &|d| {
            d["paths"][1]["measures"] = json!(["claim_total"])
        }),
    ];
    let findings = findings_after(&changes);
    let order: Vec<_> = findings
        .iter()
        .map(|finding| (finding.kind, finding.id.as_str()))
        .collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(
        order, sorted,
        "by kind in the order of reference, then by id"
    );
    for kind in AssetKind::ALL {
        assert!(
            findings.iter().any(|finding| finding.kind == kind),
            "{kind:?} in {findings:#?}"
        );
    }
    assert_eq!(
        findings,
        findings_after(&changes),
        "the same assets, the same findings"
    );

    // Each of the examples is still a valid document: these are findings of
    // the second tier only.
    for (kind, id, document) in documents() {
        let asset: Asset = load_value(kind, &document).unwrap();
        assert_eq!(asset.id(), id);
    }
}

fn definition(catalogue: &Catalogue, id: &str) -> String {
    let metric = catalogue
        .technical_metric(id)
        .unwrap_or_else(|| panic!("{id}"));
    catalogue
        .effective_definition(metric)
        .unwrap_or_else(|| panic!("{id} does not expand"))
        .to_string()
}

fn catalogue_after(changes: &[Change<'_>]) -> Catalogue {
    let mut documents = documents();
    for (kind, id, change) in changes {
        let document = documents
            .iter_mut()
            .find(|(of, name, _)| of == kind && name == id)
            .unwrap_or_else(|| panic!("no example {id}"));
        change(&mut document.2);
    }
    catalogue_of(&documents)
}

// scenario: P1-CAT-013
#[test]
fn a_technical_metric_expands_to_the_measures_of_datasets() {
    let catalogue = catalogue_of(&documents());
    let expanded = |id: &str| definition(&catalogue, id);
    const PAID: &str = "sum(claim_payments.paid_amount)";

    // A filter on the input and a filter the measure carries are one thing.
    let severity =
        format!("{PAID}[payment_type equals INDEMNITY] / count(claims) by accounting_date");
    assert_eq!(expanded("tm_indemnity_severity"), severity);
    let on_the_measure = catalogue_after(&[(TECHNICAL, "tm_indemnity_severity", &|d| {
        d["numerator"] = json!("indemnity_paid");
    })]);
    assert_eq!(
        definition(&on_the_measure, "tm_indemnity_severity"),
        severity
    );
    assert_eq!(
        on_the_measure.effective_definition(
            on_the_measure
                .technical_metric("tm_indemnity_severity")
                .unwrap()
        ),
        catalogue
            .effective_definition(catalogue.technical_metric("tm_indemnity_severity").unwrap()),
        "equal as values, not only as text"
    );

    // Each kind of calculation, down to aggregates of datasets.
    assert_eq!(
        expanded("tm_paid_total"),
        format!("{PAID} by accounting_date")
    );
    assert_eq!(
        expanded("tm_paid_per_claim"),
        format!("{PAID} / count(claims) by accounting_date"),
        "a metric built on a metric is its aggregate"
    );
    assert_eq!(
        expanded("tm_paid_growth_annual"),
        format!(
            "(({PAID} - {PAID} shifted 1 year) / {PAID} shifted 1 year) * 100 by accounting_date"
        )
    );
    assert_eq!(
        expanded("tm_expenses_prior_year"),
        format!("{PAID}[payment_type equals EXPENSE] shifted 1 year by accounting_date")
    );
    assert_eq!(
        expanded("tm_paid_year_to_date"),
        format!("{PAID} over year to date by accounting_date")
    );
    assert_eq!(
        expanded("tm_paid_trailing_year"),
        format!("{PAID} over trailing 12 month by accounting_date")
    );
    // A field that stands for no dimension is named by its dataset; the
    // conditions are in one order whatever order they were written in.
    assert_eq!(
        expanded("tm_indemnity_severity_prior_year"),
        format!(
            "{PAID}[payment_type equals INDEMNITY] shifted 1 year / count(claims)[claims.cause_cd notEquals UNKNOWN; claims.cause_cd set] shifted 1 year by accounting_date"
        )
    );

    // What is stated on an input that is a metric holds for the aggregates
    // under it. The values of `equals` are a set.
    let narrowed = catalogue_after(&[(TECHNICAL, "tm_paid_per_claim", &|d| {
        d["inputs"][0] = json!({
            "name": "tm_paid_total",
            "alias": "paid",
            "filter": [{ "member": "payment_type", "operator": "equals", "values": ["INDEMNITY", "EXPENSE", "INDEMNITY"] }],
            "offset_window": "1 month",
        });
    })]);
    assert_eq!(
        definition(&narrowed, "tm_paid_per_claim"),
        format!("{PAID}[payment_type equals EXPENSE, INDEMNITY] shifted 1 month / count(claims) by accounting_date")
    );

    // What the view says a field stands for is what counts.
    let by_report = catalogue_after(&[(TECHNICAL, "tm_paid_total", &|d| {
        d["agg_time_dimension"] = json!("reported_at");
    })]);
    assert_eq!(
        definition(&by_report, "tm_paid_total"),
        format!("{PAID} by report_date")
    );

    // What does not resolve does not expand; the check says why.
    for change in [
        (&|d: &mut Value| d["input"] = json!("paid_sum")) as &dyn Fn(&mut Value),
        &|d| d["view"] = json!("nowhere"),
        &|d| d["agg_time_dimension"] = json!("booked_at"),
        &|d| {
            d["input"] =
                json!({ "name": "paid_total", "filter": [{ "member": "kind", "operator": "set" }] })
        },
        &|d| d["input"] = json!("tm_paid_total"),
    ] {
        let broken = catalogue_after(&[(TECHNICAL, "tm_paid_total", change)]);
        let metric = broken.technical_metric("tm_paid_total").unwrap();
        assert_eq!(broken.effective_definition(metric), None);
        assert!(!broken.check().is_empty());
    }
}

// scenario: P1-CAT-014
// scenario: P1-CAT-016
#[test]
fn the_implementations_of_one_business_metric_are_compared_with_the_primary() {
    let catalogue = catalogue_of(&documents());
    assert_eq!(
        catalogue.primary("indemnity_severity").unwrap().id,
        "tm_indemnity_severity"
    );
    assert!(catalogue.primary("nothing").is_none());

    // The example states its one difference, and it is the one computed.
    let other = catalogue
        .technical_metric("tm_indemnity_severity_known_cause")
        .unwrap();
    let differences = catalogue.differences(other).unwrap();
    assert_eq!(differences.len(), 1, "{differences:#?}");
    assert_eq!(differences[0].kind, DifferenceKind::Filter);
    assert_eq!(
        differences[0].to_string(),
        "filter: `claims.cause_cd set on count(claims)` where the primary has `none`"
    );
    assert!(other.deviation.is_some());
    // The numerator is written on another measure and is no difference.
    let primary = catalogue.technical_metric("tm_indemnity_severity").unwrap();
    assert_eq!(
        catalogue.differences(primary),
        None,
        "the primary is what others are compared with"
    );
    assert_eq!(
        catalogue.differences(catalogue.technical_metric("tm_paid_total_fast").unwrap()),
        Some(vec![])
    );
    assert_eq!(
        catalogue.differences(catalogue.technical_metric("tm_paid_trailing_year").unwrap()),
        None
    );

    const OTHER: &str = "tm_indemnity_severity_known_cause";
    // A difference that is not stated.
    let findings = findings_after(&[(TECHNICAL, OTHER, &|d| {
        d.as_object_mut().unwrap().remove("deviation");
    })]);
    assert_finding(&findings, OTHER, "", "undeclared_difference");
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(
        findings[0].issue.message,
        "This does not compute what the primary `tm_indemnity_severity` computes; say so in `deviation`. filter: `claims.cause_cd set on count(claims)` where the primary has `none`"
    );
    // A deviation stated where there is none.
    let findings = findings_after(&[(TECHNICAL, OTHER, &|d| {
        d["denominator"] = json!("claim_count")
    })]);
    assert_finding(&findings, OTHER, "/deviation", "no_difference");
    assert_eq!(findings.len(), 1, "{findings:#?}");
    // The same calculation on the same data with the same profile and coverage.
    let same: &dyn Fn(&mut Value) = &|d| {
        d["denominator"] = json!("claim_count");
        d.as_object_mut().unwrap().remove("deviation");
        d["coverage"] = json!({ "from": "2024-01-01" });
    };
    let findings = findings_after(&[(TECHNICAL, OTHER, same)]);
    assert_finding(&findings, OTHER, "", "duplicate");
    assert_eq!(findings.len(), 1, "{findings:#?}");
    // With a reason in its profile, or another coverage, it is a second implementation.
    for reason in [
        (&|d: &mut Value| d["profile"]["freshness"] = json!("intraday")) as &dyn Fn(&mut Value),
        &|d| d["coverage"] = json!({ "from": "2025-01-01" }),
        &|d| {
            d["profile"]["exactness"] = json!("approximate");
            d["profile"]["tolerance"] = json!(0.01);
        },
    ] {
        let findings = findings_after(&[(TECHNICAL, OTHER, &|d| {
            same(d);
            reason(d);
        })]);
        assert_eq!(findings, []);
    }

    // Each kind of difference in the calculation is one that has to be stated.
    for (change, kind) in [
        (&|d: &mut Value| d["numerator"] = json!("paid_total")) as &dyn Fn(&mut Value),
        &|d| d["numerator"] = json!("payment_count"),
        &|d| d["numerator"] = json!({ "name": "indemnity_paid", "offset_window": "1 year" }),
        &|d| d["agg_time_dimension"] = json!("reported_at"),
    ]
    .into_iter()
    .zip([
        DifferenceKind::Filter,
        DifferenceKind::Measure,
        DifferenceKind::Offset,
        DifferenceKind::Time,
    ]) {
        let changed = catalogue_after(&[(TECHNICAL, OTHER, &|d| {
            d["denominator"] = json!("claim_count");
            change(d);
        })]);
        let differences = changed
            .differences(changed.technical_metric(OTHER).unwrap())
            .unwrap();
        assert!(
            differences.iter().any(|difference| difference.kind == kind),
            "{kind:?}: {differences:#?}"
        );
        assert!(differences
            .iter()
            .all(|difference| difference.kind.is_logic()));
        assert_eq!(changed.check(), [], "stated, so accepted: {kind:?}");
    }
    let reshaped = catalogue_after(&[(TECHNICAL, OTHER, &|d| {
        *d = json!({
            "id": OTHER, "version": 1,
            "implements": { "metric": "indemnity_severity", "version": 2 },
            "view": "claims_overview", "type": "derived",
            "expr": "paid / claims * 1", "inputs": [
                { "name": "indemnity_paid", "alias": "paid" },
                { "name": "claim_count", "alias": "claims" },
            ],
            "agg_time_dimension": "paid_at",
            "profile": { "grain": "detail", "freshness": "daily", "exactness": "exact", "role": "alternative" },
            "priority": 5,
        });
    })]);
    let differences = reshaped
        .differences(reshaped.technical_metric(OTHER).unwrap())
        .unwrap();
    assert_eq!(differences.len(), 1);
    assert_eq!(differences[0].kind, DifferenceKind::Expression);
    assert_finding(&reshaped.check(), OTHER, "", "undeclared_difference");

    // Several implementations and none to compare with.
    let findings = findings_after(&[(TECHNICAL, "tm_paid_total", &|d| {
        d["profile"]["role"] = json!("alternative");
        d["priority"] = json!(3);
    })]);
    assert_finding(&findings, "tm_paid_total", "/profile/role", "no_primary");
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(findings[0]
        .issue
        .message
        .starts_with("`tm_paid_total`, `tm_paid_total_fast` implement `paid_total`"));
    let alone: [Change<'_>; 2] = [
        (TECHNICAL, "tm_paid_total", &|d| {
            d["profile"]["role"] = json!("alternative")
        }),
        (TECHNICAL, "tm_paid_total_fast", &|d| {
            d["profile"]["role"] = json!("deprecated")
        }),
    ];
    assert_eq!(
        findings_after(&alone),
        [],
        "one that is left needs nothing to be compared with"
    );
}

/// The examples with the fast implementation of paid on a table of daily
/// totals: another dataset and another view.
fn with_daily_totals(changes: &[Change<'_>]) -> Catalogue {
    let mut documents = documents();
    documents.push((
        DATASET,
        "claim_payments_daily".to_owned(),
        json!({
            "id": "claim_payments_daily", "version": 1, "name": "Claim payments, daily totals",
            "data_source": "warehouse", "table": "dw.ins_claim_payment_daily",
            "grain": ["paid_day", "line_of_business"],
            "fields": [
                { "name": "paid_day", "type": "time", "dimension": "accounting_date" },
                { "name": "booked_day", "type": "time" },
                { "name": "line_of_business", "type": "string", "dimension": "line_of_business" },
                { "name": "paid_amount", "type": "number" },
            ],
            "measures": [{ "name": "paid_total", "agg": "sum", "expr": "paid_amount", "additivity": "additive" }],
        }),
    ));
    documents.push((
        VIEW,
        "claims_daily".to_owned(),
        json!({
            "id": "claims_daily", "version": 1, "root": "claim_payments_daily",
            "paths": [{
                "path": "claim_payments_daily",
                "measures": ["paid_total"],
                "fields": ["paid_day", "booked_day", "line_of_business"],
            }],
        }),
    ));
    for (kind, id, document) in &mut documents {
        if *kind == TECHNICAL && id == "tm_paid_total_fast" {
            document["view"] = json!("claims_daily");
            document["agg_time_dimension"] = json!("paid_day");
        }
    }
    for (kind, id, change) in changes {
        let document = documents
            .iter_mut()
            .find(|(of, name, _)| of == kind && name == id)
            .unwrap_or_else(|| panic!("no example {id}"));
        change(&mut document.2);
    }
    catalogue_of(&documents)
}

// scenario: P1-CAT-015
#[test]
fn another_dataset_is_a_difference_of_place_and_dimensions_are_what_is_compared() {
    const FAST: &str = "tm_paid_total_fast";
    let catalogue = with_daily_totals(&[]);
    assert_eq!(catalogue.check(), []);
    assert_eq!(
        definition(&catalogue, FAST),
        "sum(claim_payments_daily.paid_amount) by accounting_date"
    );
    let differences = catalogue
        .differences(catalogue.technical_metric(FAST).unwrap())
        .unwrap();
    assert_eq!(differences.len(), 1, "{differences:#?}");
    assert_eq!(differences[0].kind, DifferenceKind::Source);
    assert!(
        !differences[0].kind.is_logic(),
        "whether it is the same quantity is for reconciliation"
    );
    assert_eq!(
        differences[0].to_string(),
        "source: `sum(claim_payments_daily.paid_amount)` where the primary has `sum(claim_payments.paid_amount)`"
    );
    // A deviation would say more than the definitions show.
    let stated = with_daily_totals(&[(TECHNICAL, FAST, &|d| {
        d["deviation"] = json!("Another table.")
    })]);
    assert_finding(&stated.check(), FAST, "/deviation", "no_difference");

    // The same condition on each side, each on its own field of one dimension.
    let motor = json!({
        "name": "paid_total",
        "filter": [{ "member": "line_of_business", "operator": "equals", "values": ["MOTOR"] }],
    });
    let both: [Change<'_>; 2] = [
        (TECHNICAL, "tm_paid_total", &|d| d["input"] = motor.clone()),
        (TECHNICAL, FAST, &|d| d["input"] = motor.clone()),
    ];
    let narrowed = with_daily_totals(&both);
    assert_eq!(narrowed.check(), []);
    assert_eq!(
        definition(&narrowed, "tm_paid_total"),
        "sum(claim_payments.paid_amount)[line_of_business equals MOTOR] by accounting_date"
    );
    let kinds = |catalogue: &Catalogue| -> Vec<DifferenceKind> {
        catalogue
            .differences(catalogue.technical_metric(FAST).unwrap())
            .unwrap()
            .iter()
            .map(|difference| difference.kind)
            .collect()
    };
    assert_eq!(kinds(&narrowed), [DifferenceKind::Source]);

    // On one side only, it is a difference to state.
    let one_side = with_daily_totals(&[(TECHNICAL, FAST, &|d| d["input"] = motor.clone())]);
    assert_eq!(
        kinds(&one_side),
        [DifferenceKind::Source, DifferenceKind::Filter]
    );
    assert_finding(&one_side.check(), FAST, "", "undeclared_difference");
    // And counted by a time that stands for no shared dimension.
    let other_time = with_daily_totals(&[(TECHNICAL, FAST, &|d| {
        d["agg_time_dimension"] = json!("booked_day")
    })]);
    assert_eq!(
        kinds(&other_time),
        [DifferenceKind::Source, DifferenceKind::Time]
    );
    let finding = other_time.check();
    assert_finding(&finding, FAST, "", "undeclared_difference");
    assert!(
        finding[0].issue.message.ends_with(
            "time: `claim_payments_daily.booked_day` where the primary has `accounting_date`"
        ),
        "only what is a difference of logic is named: {}",
        finding[0].issue.message
    );
}

// scenario: P1-CAT-017
#[test]
fn a_baseline_is_of_a_business_metric_and_can_be_asked_of_what_names_it() {
    let catalogue = catalogue_of(&documents());
    let baseline = catalogue.baseline("finance_monthly_2026").unwrap();
    assert_eq!(
        (baseline.metric.as_str(), baseline.rows.len()),
        ("indemnity_severity", 3)
    );
    assert_eq!(baseline.rows[1].slice["line_of_business"], "PROPERTY");
    assert!(baseline.rows[2].slice.is_empty(), "a value for the whole");
    assert_eq!(catalogue.baselines().count(), 1);
    let named = catalogue.technical_metric("tm_indemnity_severity").unwrap();
    assert_eq!(named.baseline.as_ref().unwrap().source, baseline.id);

    const NAME: &str = "finance_monthly_2026";
    const METRIC: &str = "tm_indemnity_severity";
    // The baseline itself: its metric, its dimensions and their values.
    let findings = findings_after(&[(BASELINE, NAME, &|d| {
        d["rows"][0]["where"] =
            json!({ "line_of_business": "MARINE", "channel": "DIRECT", "region": "anything" });
    })]);
    assert_finding(&findings, NAME, "/rows/0/where/line_of_business", "scope");
    assert_finding(&findings, NAME, "/rows/0/where/channel", "unresolved");
    // `region` exists and does not list its values, so any is taken; the view
    // has a field for it, so it can be asked. `channel` cannot.
    assert_finding(&findings, METRIC, "/baseline/source", "scope");
    assert_eq!(findings.len(), 3, "{findings:#?}");

    let findings = findings_after(&[(BASELINE, NAME, &|d| d["metric"] = json!("loss_ratio"))]);
    assert_finding(&findings, NAME, "/metric", "unresolved");
    assert_finding(&findings, METRIC, "/baseline/source", "other_metric");
    assert_eq!(findings.len(), 2, "{findings:#?}");

    // What names a baseline: it is one, of the same business metric.
    let findings = findings_after(&[(TECHNICAL, METRIC, &|d| {
        d["baseline"]["source"] = json!("audited_2026")
    })]);
    assert_finding(&findings, METRIC, "/baseline/source", "unresolved");
    assert_eq!(findings.len(), 1);
    let findings = findings_after(&[(TECHNICAL, "tm_paid_total", &|d| {
        d["baseline"] = json!({ "source": NAME, "tolerance": 0 });
    })]);
    assert_finding(
        &findings,
        "tm_paid_total",
        "/baseline/source",
        "other_metric",
    );
    assert_eq!(
        findings[0].issue.message,
        "`finance_monthly_2026` holds values of `indemnity_severity`, and this implements `paid_total`"
    );

    // Nothing of the baseline within what the implementation covers.
    for coverage in [
        json!({ "from": "2026-02-01" }),
        json!({ "to": "2026-03-30" }),
        json!({ "scope": { "line_of_business": ["LIABILITY"] }, "to": "2025-12-31" }),
    ] {
        let findings =
            findings_after(&[(TECHNICAL, METRIC, &|d| d["coverage"] = coverage.clone())]);
        assert_finding(&findings, METRIC, "/baseline/source", "coverage");
        assert_eq!(findings.len(), 1, "{coverage}: {findings:#?}");
    }
    // One row within is enough: the scope leaves the value for the whole and one line.
    let findings = findings_after(&[(TECHNICAL, METRIC, &|d| {
        d["coverage"] = json!({ "from": "2026-01-01", "to": "2026-03-31", "scope": { "line_of_business": ["PROPERTY"] } });
    })]);
    assert_eq!(findings, []);

    // The same alternative of the metric may name it too, or none.
    let findings = findings_after(&[(TECHNICAL, "tm_indemnity_severity_known_cause", &|d| {
        d["baseline"] = json!({ "source": NAME, "tolerance": 0.02 });
    })]);
    assert_eq!(findings, []);
}

// scenario: P1-CAT-018
#[test]
fn an_input_that_counts_as_zero_is_in_the_definition_and_is_a_difference_of_logic() {
    const NET: &str = "tm_paid_net_of_expenses";
    const PLAIN: &str = "tm_paid_net_plain";
    const PAID: &str = "sum(claim_payments.paid_amount)";
    let expenses = format!("{PAID}[payment_type equals EXPENSE]");

    // The zero is said of the input it is written on, and of no other.
    let catalogue = catalogue_of(&documents());
    assert_eq!(catalogue.check(), []);
    assert_eq!(
        definition(&catalogue, NET),
        format!("{PAID} - ({expenses} or 0) by accounting_date")
    );
    assert_eq!(
        definition(&catalogue, "tm_expenses_per_claim"),
        format!("({expenses} or 0) / count(claims) by accounting_date")
    );

    // The same calculation without the zero, as an alternative.
    let alternative = |change: &dyn Fn(&mut Value)| {
        let mut documents = documents();
        let mut plain = documents
            .iter()
            .find(|(kind, id, _)| *kind == TECHNICAL && id == NET)
            .unwrap()
            .2
            .clone();
        plain["id"] = json!(PLAIN);
        plain["profile"]["role"] = json!("alternative");
        plain["priority"] = json!(-1);
        plain["inputs"][1]
            .as_object_mut()
            .unwrap()
            .remove("fill_nulls_with");
        change(&mut plain);
        documents.push((TECHNICAL, PLAIN.to_owned(), plain));
        catalogue_of(&documents)
    };
    let stated = alternative(&|plain| {
        plain["deviation"] = json!("A line without expenses has no value here.");
    });
    assert_eq!(stated.check(), []);
    let differences = stated
        .differences(stated.technical_metric(PLAIN).unwrap())
        .unwrap();
    assert_eq!(differences.len(), 1, "{differences:#?}");
    assert_eq!(differences[0].kind, DifferenceKind::Fill);
    assert!(
        differences[0].kind.is_logic(),
        "it changes what is computed"
    );
    assert_eq!(
        differences[0].to_string(),
        format!("fill: `none` where the primary has `0 where {expenses} has no value`")
    );
    // Unsaid, it is refused like any other difference of logic.
    let unsaid = alternative(&|_| {});
    let findings = unsaid.check();
    assert_finding(&findings, PLAIN, "", "undeclared_difference");
    assert_eq!(findings.len(), 1, "{findings:#?}");

    // The other way round: the alternative counts as zero and the primary does not.
    let mut documents = documents();
    let mut share = documents
        .iter()
        .find(|(kind, id, _)| *kind == TECHNICAL && id == "tm_expense_share")
        .unwrap()
        .2
        .clone();
    share["id"] = json!("tm_expense_share_filled");
    share["profile"]["role"] = json!("alternative");
    share["priority"] = json!(-1);
    share["inputs"][0]["fill_nulls_with"] = json!(0);
    share["deviation"] = json!("No expense counts as a share of zero.");
    documents.push((TECHNICAL, "tm_expense_share_filled".to_owned(), share));
    let catalogue = catalogue_of(&documents);
    assert_eq!(catalogue.check(), []);
    let differences = catalogue
        .differences(
            catalogue
                .technical_metric("tm_expense_share_filled")
                .unwrap(),
        )
        .unwrap();
    assert_eq!(differences.len(), 1, "{differences:#?}");
    assert_eq!(
        differences[0].to_string(),
        format!("fill: `0 where {expenses} has no value` where the primary has `none`")
    );

    // A metric built on one that counts as zero keeps the zero where it was.
    let mut documents = self::documents();
    documents.push((
        BUSINESS,
        "net_share".to_owned(),
        json!({
            "id": "net_share", "version": 1, "name": "Net share",
            "definition": "Paid net of expenses, as a share of paid.", "owner": "claims-analytics",
        }),
    ));
    documents.push((
        TECHNICAL,
        "tm_net_share".to_owned(),
        json!({
            "id": "tm_net_share", "version": 1,
            "implements": { "metric": "net_share", "version": 1 },
            "view": "claims_overview", "type": "ratio",
            "numerator": NET, "denominator": "paid_total",
            "agg_time_dimension": "paid_at",
            "profile": { "grain": "detail", "freshness": "daily", "exactness": "exact", "role": "primary" },
        }),
    ));
    let catalogue = catalogue_of(&documents);
    assert_eq!(catalogue.check(), []);
    assert_eq!(
        definition(&catalogue, "tm_net_share"),
        format!("({PAID} - ({expenses} or 0)) / {PAID} by accounting_date")
    );
}
