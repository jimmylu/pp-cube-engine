//! The cases on a projected model, as the manifests carry them.

use pp_cube_conformance::{manifest_with_sources, model_text, semantic};
use serde_json::Value;

const CASES: [&str; 9] = [
    "sl_paid_by_line",
    "sl_indemnity_severity_by_line",
    "sl_net_of_expenses_by_line",
    "sl_paid_prior_year",
    "sl_paid_change_by_line",
    "sl_paid_year_to_date_by_month",
    "sl_paid_per_claim_by_line",
    "sl_collision_paid_by_line",
    "security_on_projected_view",
];

fn manifest(dialect: &str) -> Value {
    serde_json::from_str(&manifest_with_sources(dialect).unwrap()).unwrap()
}

// scenario: P1-EXEC-001
#[test]
fn the_shared_model_holds_the_projection_and_every_engine_is_given_its_cases() {
    // The assets are consistent and project; nothing is written by hand.
    let catalogue = semantic::catalogue().unwrap();
    assert_eq!(catalogue.check(), []);
    let projected = semantic::model_yaml().unwrap();
    assert!(!projected.contains("null"), "{projected}");

    // One document holds the hand-written models and the projected one.
    let model = pp_cube_model::load_yaml(model_text()).unwrap();
    assert_eq!(pp_cube_model::validate_model(&model), []);
    for dataset in ["payment_rows", "claim_rows", "policy_rows", "product_rows"] {
        let cube = model
            .cubes
            .iter()
            .find(|cube| cube.name == dataset)
            .unwrap();
        assert_eq!(cube.public, Some(false), "{dataset}");
    }
    assert!(
        model.cubes.iter().any(|cube| cube.name == "claim_payments"),
        "the insurance model"
    );
    let view = model
        .views
        .iter()
        .find(|view| view.name == "paid_claims")
        .unwrap();
    assert_eq!(view.cubes.len(), 3);
    // The mandatory filter is what the cube selects from.
    let payments = model
        .cubes
        .iter()
        .find(|cube| cube.name == "payment_rows")
        .unwrap();
    assert_eq!(
        payments.sql.as_deref(),
        Some("SELECT * FROM dw.ins_claim_payment WHERE paid_amount >= 100")
    );

    // Every technical metric of the assets is asked by a case.
    let asked = semantic::cases();
    assert_eq!(
        asked.iter().map(|case| case.name).collect::<Vec<_>>(),
        CASES
    );
    for metric in catalogue.technical_metrics() {
        let member = format!("\"paid_claims.{}\"", metric.id);
        assert!(
            asked.iter().any(|case| case.query.contains(&member)),
            "{member}"
        );
    }

    // The three engines are given the same cases with the same expected rows.
    let (presto, doris, druid) = (manifest("presto"), manifest("doris"), manifest("druid"));
    let case = |manifest: &Value, name: &str| -> Value {
        manifest["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["name"] == name)
            .unwrap_or_else(|| panic!("{name} in {}", manifest["dialect"]))
            .clone()
    };
    for name in CASES {
        let on_presto = case(&presto, name);
        for other in [&doris, &druid] {
            let there = case(other, name);
            assert_eq!(there["columns"], on_presto["columns"], "{name}");
            assert_eq!(there["rows"], on_presto["rows"], "{name}");
        }
        assert!(!on_presto["rows"].as_array().unwrap().is_empty(), "{name}");
        // Read through the mandatory filter on every engine.
        for manifest in [&presto, &doris, &druid] {
            let sql = case(manifest, name)["sql"].as_str().unwrap().to_owned();
            assert!(
                sql.contains("WHERE paid_amount >= 100)"),
                "{name} on {}: {sql}",
                manifest["dialect"]
            );
        }
    }
    // The model Druid is given reads its own schema and time column.
    let on_druid = druid["model"].as_str().unwrap();
    assert!(on_druid.contains("SELECT * FROM druid.ins_claim_payment WHERE paid_amount >= 100"));
    assert!(on_druid.contains("sql: '{CUBE}.__time'"));
    assert!(!on_druid.contains("{CUBE}.paid_at"));

    // Where the kernel leaves Cube Core on Druid is stated case by case.
    let differs: Vec<&str> = CASES
        .into_iter()
        .filter(|name| case(&druid, name)["cube_core"] == "differs")
        .collect();
    assert_eq!(
        differs,
        [
            "sl_paid_prior_year",
            "sl_paid_change_by_line",
            "sl_paid_year_to_date_by_month"
        ]
    );
    assert!(CASES
        .iter()
        .all(|name| case(&presto, name).get("cube_core").is_none()));
}
