//! Joins from a dimension's dataset to a fact, compiled for Presto and Doris.
//!
//! The snapshots are the SQL the pinned planner emits with the templates of
//! the dialect, followed by the parameters in placeholder order. Nobody has
//! executed them here; execution belongs to tiers T1 and T2.

mod support;
use support::compile;

use std::sync::Arc;

use pp_cube_compile::{CompileContext, CompileError, Compiled, DialectId};
use pp_cube_model::{load_query, load_yaml};

const MODEL: &str = include_str!("fixtures/one_to_many.yaml");

fn compile_with(dialect: DialectId, query: &str) -> Result<Compiled, CompileError> {
    let model = Arc::new(load_yaml(MODEL).expect("the model loads"));
    let query = load_query(query).expect("the query loads");
    let context = CompileContext {
        request_id: String::new(),
        dialect,
        timezone: "UTC".to_owned(),
        security_filters: Vec::new(),
    };
    compile(&model, &query, &context)
}

/// SQL and parameters of `query` in `dialect`, as one text to snapshot.
fn compiled(dialect: DialectId, query: &str) -> String {
    let compiled = compile_with(dialect, query).expect("the query compiles");
    format!("{}\n-- parameters: {:?}", compiled.sql, compiled.parameters)
}

fn failure(dialect: DialectId, query: &str) -> String {
    match compile_with(dialect, query) {
        Err(CompileError::Unsupported(message)) => message,
        other => panic!("expected an unsupported failure, got {other:?}"),
    }
}

// scenario: B2-JOIN-004
#[test]
fn a_sum_of_the_cube_a_one_to_many_join_repeats_is_aggregated_over_its_keys() {
    let query = r#"{"measures":["channels.budget"],"dimensions":["sales.category_cd"],"order":[["sales.category_cd","asc"]]}"#;
    insta::assert_snapshot!("presto", compiled(DialectId::Presto, query));
    insta::assert_snapshot!("doris", compiled(DialectId::Doris, query));
}

// scenario: B2-JOIN-004
#[test]
fn a_count_of_the_cube_a_one_to_many_join_repeats_counts_its_keys() {
    insta::assert_snapshot!(compiled(
        DialectId::Presto,
        r#"{"measures":["channels.channel_count"],"dimensions":["sales.category_cd"],"order":[["sales.category_cd","asc"]]}"#
    ));
}

// scenario: B2-JOIN-004
#[test]
fn a_measure_of_the_cube_the_join_leads_to_is_aggregated_in_one_select() {
    insta::assert_snapshot!(compiled(
        DialectId::Presto,
        r#"{"measures":["sales.amount"],"dimensions":["channels.channel_name"],"order":[["channels.channel_name","asc"]]}"#
    ));
}

// scenario: B2-JOIN-005
#[test]
fn measures_of_both_sides_are_aggregated_apart_and_combined() {
    insta::assert_snapshot!(compiled(
        DialectId::Presto,
        r#"{"measures":["channels.budget","sales.amount"],"dimensions":["sales.category_cd"],"order":[["sales.category_cd","asc"]]}"#
    ));
}

// scenario: B2-JOIN-005
#[test]
fn the_cube_the_joins_start_from_is_read_alone_beside_two_facts() {
    // The dimension is joined to each fact on its own, and its measure is read
    // from the dimension alone: no tree joins it to both facts.
    insta::assert_snapshot!(compiled(
        DialectId::Presto,
        r#"{"measures":["channels.budget","sales.amount","refunds.amount"],"dimensions":["channels.channel_name"],"order":[["channels.channel_name","asc"]]}"#
    ));
}

// scenario: B2-JOIN-005
#[test]
fn a_view_rooted_at_the_dimension_carries_both_sides() {
    insta::assert_snapshot!(compiled(
        DialectId::Presto,
        r#"{"measures":["channel_overview.budget","channel_overview.amount"],"dimensions":["channel_overview.category_cd"],"order":[["channel_overview.category_cd","asc"]]}"#
    ));
}

// scenario: B2-JOIN-002
#[test]
fn a_window_or_a_shift_over_repeated_rows_is_refused_by_name() {
    for dialect in [DialectId::Presto, DialectId::Doris] {
        let window = failure(
            dialect,
            r#"{"measures":["channels.budget_3d"],"dimensions":["sales.category_cd"],
                "timeDimensions":[{"dimension":"sales.sold_at","granularity":"day",
                "dateRange":["2026-10-01","2026-10-31"]}]}"#,
        );
        assert!(window.contains("channels.budget_3d"), "{window}");
        assert!(window.contains("repeated rows"), "{window}");
        let shift = failure(
            dialect,
            r#"{"measures":["channels.budget_prior_day"],"dimensions":["sales.category_cd"],
                "timeDimensions":[{"dimension":"channels.opened_at","granularity":"day",
                "dateRange":["2026-10-01","2026-10-31"]}]}"#,
        );
        assert!(shift.contains("channels.budget_prior_day"), "{shift}");
        assert!(shift.contains("repeated rows"), "{shift}");
    }
}

// scenario: B2-JOIN-006
#[test]
fn a_filter_on_a_count_of_repeated_rows_is_refused_by_name() {
    let message = failure(
        DialectId::Presto,
        r#"{"measures":["sales.amount"],"dimensions":["sales.category_cd"],
            "filters":[{"member":"channels.channel_count","operator":"gt","values":["1"]}]}"#,
    );
    assert!(message.contains("channels.channel_count"), "{message}");
    assert!(message.contains("one_to_many"), "{message}");
}

#[test]
fn druid_answers_the_join_as_the_other_engines_do() {
    let query = r#"{"measures":["sales.amount"],"dimensions":["channels.channel_name"],"order":[["channels.channel_name","asc"]]}"#;
    let druid = compile_with(DialectId::Druid, query).expect("Druid compiles it");
    assert!(
        druid.sql.contains(
            "FROM  dw.dim_channel  AS \"channels\"\nLEFT JOIN  dw.sales_dtl  AS \"sales\""
        ),
        "{}",
        druid.sql
    );
    // And the repeated cube's measure over its distinct keys.
    let query = r#"{"measures":["channels.budget"],"dimensions":["sales.category_cd"],"order":[["sales.category_cd","asc"]]}"#;
    let druid = compile_with(DialectId::Druid, query).expect("Druid compiles it");
    assert!(druid.sql.contains("DISTINCT"), "{}", druid.sql);
}

// scenario: B2-JOIN-008
#[test]
fn the_rows_are_the_rows_of_the_cube_the_join_starts_from() {
    // The join is written from the dimension: a sale without a channel is not
    // read, and a channel without a sale is read with no value in the measure.
    let sql = compiled(
        DialectId::Presto,
        r#"{"measures":["sales.amount"],"dimensions":["channels.channel_name"],"order":[["channels.channel_name","asc"]]}"#,
    );
    assert!(
        sql.contains(
            "FROM  dw.dim_channel  AS \"channels\"\nLEFT JOIN  dw.sales_dtl  AS \"sales\""
        ),
        "{sql}"
    );
    // The other way round the dimension's own measure would be read from the
    // fact's rows.
    let sql = compiled(
        DialectId::Presto,
        r#"{"measures":["channels.channel_count"],"dimensions":["sales.category_cd"],"order":[["sales.category_cd","asc"]]}"#,
    );
    assert!(
        sql.contains(
            "FROM  dw.dim_channel  AS \"channels\"\nLEFT JOIN  dw.sales_dtl  AS \"sales\""
        ),
        "{sql}"
    );
}
