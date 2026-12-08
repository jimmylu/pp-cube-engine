//! Loading a model from YAML and from JSON.

use pp_cube_model::{
    load_json, load_yaml, Dimension, DimensionType as D, LoadError, Measure, MeasureFilter,
    MeasureType as M, Model,
};
use serde_json::json;

const YAML: &str = include_str!("fixtures/baseline.yaml");
const JSON: &str = include_str!("fixtures/baseline.json");

fn yaml_model() -> Model {
    load_yaml(YAML).expect("the YAML fixture loads")
}

// scenario: B0-MODEL-001
#[test]
fn yaml_and_json_load_the_same_model() {
    assert_eq!(Ok(yaml_model()), load_json(JSON));
}

// scenario: B0-MODEL-001
#[test]
fn every_dimension_type_is_loaded() {
    let model = yaml_model();

    let types: Vec<_> = model.cubes[0]
        .dimensions
        .iter()
        .map(|d| d.dimension_type)
        .collect();

    assert_eq!(types, [D::Number, D::String, D::Boolean, D::Time]);
}

// scenario: B0-MODEL-001
#[test]
fn every_measure_type_is_loaded() {
    let model = yaml_model();

    let types: Vec<_> = model.cubes[0]
        .measures
        .iter()
        .map(|m| m.measure_type)
        .collect();

    assert_eq!(
        types,
        [
            M::Count,
            M::CountDistinct,
            M::Sum,
            M::Avg,
            M::Min,
            M::Max,
            M::Number
        ]
    );
}

// scenario: B0-MODEL-001
#[test]
fn optional_dimension_fields_and_meta_are_loaded_as_written() {
    let expected = Dimension {
        name: "order_no".into(),
        sql: "{CUBE}.order_no".into(),
        dimension_type: D::Number,
        primary_key: true,
        title: Some("Order number".into()),
        description: Some("Order identifier".into()),
        public: Some(false),
        // Neither float is one a parser that rounds reads exactly.
        meta: Some(json!({
            "owner": "team-a", "tier": 2, "ratio": 1.2699041298821259, "tolerance": 1.5e-30,
            "certified": true, "retired_on": null, "tags": ["finance", "daily"],
            "contact": {"channel": "analytics"}
        })),
        granularities: vec![],
    };

    assert_eq!(yaml_model().cubes[0].dimensions[0], expected);
}

// scenario: B0-MODEL-001
#[test]
fn optional_measure_fields_are_loaded_as_written() {
    let expected = Measure {
        name: "amount".into(),
        measure_type: M::Sum,
        sql: Some("{CUBE}.amount".into()),
        filters: vec![MeasureFilter {
            sql: "{CUBE}.category_cd = 'TOY'".into(),
        }],
        title: Some("Amount".into()),
        description: Some("Net sales amount".into()),
        public: Some(true),
        meta: Some(json!({"unit": "each"})),
        format: Some("currency".into()),
        rolling_window: None,
        multi_stage: None,
        time_shift: vec![],
    };

    assert_eq!(yaml_model().cubes[0].measures[2], expected);
}

#[test]
fn model_survives_a_json_round_trip() {
    let model = yaml_model();

    let text = serde_json::to_string(&model).expect("a model serialises");

    assert_eq!(load_json(&text), Ok(model));
}

#[test]
fn contract_types_can_be_shared_across_threads() {
    fn assert_send_sync<T: Send + Sync>() {}

    assert_send_sync::<Model>();
    assert_send_sync::<LoadError>();
}

// scenario: B2-MODEL-001
#[test]
fn a_one_to_many_join_loads_from_both_formats_and_survives_a_round_trip() {
    let json = json!({
        "cubes": [
            {
                "name": "channels",
                "sql_table": "dw.dim_channel",
                "data_source": "warehouse",
                "joins": [{
                    "name": "sales",
                    "relationship": "one_to_many",
                    "sql": "{CUBE}.channel_cd = {sales.channel_cd}"
                }],
                "dimensions": [
                    {"name": "channel_cd", "sql": "{CUBE}.channel_cd", "type": "string", "primary_key": true}
                ]
            },
            {
                "name": "sales",
                "sql_table": "dw.sales_dtl",
                "data_source": "warehouse",
                "dimensions": [
                    {"name": "sale_id", "sql": "{CUBE}.sale_id", "type": "number", "primary_key": true},
                    {"name": "channel_cd", "sql": "{CUBE}.channel_cd", "type": "string"}
                ],
                "measures": [{"name": "amount", "type": "sum", "sql": "{CUBE}.amount"}]
            }
        ]
    })
    .to_string();
    let yaml = serde_norway::to_string(&serde_json::from_str::<serde_json::Value>(&json).unwrap())
        .expect("the document is YAML");

    let from_json = load_json(&json).expect("the JSON loads");
    let from_yaml = load_yaml(&yaml).expect("the YAML loads");

    assert_eq!(from_json, from_yaml);
    assert_eq!(
        from_json.cubes[0].joins[0].relationship,
        pp_cube_model::Relationship::OneToMany
    );
    assert_eq!(
        load_json(&serde_json::to_string(&from_json).unwrap()),
        Ok(from_json)
    );
}
