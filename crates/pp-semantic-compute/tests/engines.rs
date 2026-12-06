//! Metrics computed on running engines.
//!
//! Not run by `cargo test`: the engines have to be there, with the insurance
//! fixture of the execution manifests loaded. Name their URLs and run the
//! ignored tests:
//!
//! ```sh
//! PPCUBE_PRESTO_URL=http://127.0.0.1:8080 PPCUBE_DRUID_URL=http://127.0.0.1:8888 \
//!   cargo test -p pp-semantic-compute --test engines -- --ignored
//! ```

use std::process::Command;

use pp_semantic_compute::{compute, Answer};
use pp_semantic_execute::Connections;
use pp_semantic_metric::parse;
use pp_semantic_release::AssetFile;
use serde_json::{json, Value};

mod support;
use support::{Scratch, LINE, VERSION};

fn url(variable: &str) -> String {
    std::env::var(variable)
        .unwrap_or_else(|_| panic!("{variable} names the URL of the engine to test on"))
}

/// The rows of an answer, with numbers as floats so that 300 is 300.0.
fn values(answer: &Answer) -> Vec<Vec<Value>> {
    answer
        .rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| cell.as_f64().map_or_else(|| cell.clone(), Value::from))
                .collect()
        })
        .collect()
}

/// What the execution cases expect of the same fixture, asked by business
/// metric and dimension instead of by member.
fn metrics_are_computed(files: &[AssetFile], connections_text: &str) {
    let scratch = Scratch::released(files);
    let snapshot = scratch.snapshot();
    scratch.write("connections.yaml", connections_text);
    let connections = Connections::load(&scratch.path("connections.yaml")).unwrap();
    let ask = |document: Value| {
        let query = parse(&document.to_string()).unwrap();
        compute(&snapshot, &query, &connections)
            .unwrap_or_else(|error| panic!("{document}: {error}"))
    };

    // Of all time, by line; the rows come by the dimension, whatever the engine.
    let paid = ask(json!({ "metric": "paid_losses", "dimensions": ["loss_line"] }));
    assert_eq!(
        values(&paid),
        [
            [json!("LIABILITY"), json!(3400.0)],
            [json!("MOTOR"), json!(5450.0)],
            [json!("PROPERTY"), json!(300.0)],
        ]
    );
    assert_eq!(paid.basis.implementation.technical_metric, "m_paid");

    // A ratio with a filter on its input, over a period.
    let severity = ask(json!({
        "metric": "indemnity_severity",
        "dimensions": ["loss_line"],
        "time": { "from": "2026-01-01", "to": "2026-12-31" },
    }));
    assert_eq!(
        values(&severity),
        [
            [json!("LIABILITY"), json!(3000.0)],
            [json!("MOTOR"), json!(2250.0)],
            [json!("PROPERTY"), json!(300.0)],
        ]
    );

    // By month with a filter by a dimension: times in one form and in
    // order, and the months add up to the year.
    let motor = json!([{ "dimension": "loss_line", "operator": "equals", "values": ["MOTOR"] }]);
    let by_month = ask(json!({
        "metric": "paid_losses",
        "time": { "from": "2026-01-01", "to": "2026-12-31", "granularity": "month" },
        "filters": motor,
    }));
    let months: Vec<&str> = by_month
        .rows
        .iter()
        .map(|row| row[0].as_str().unwrap())
        .collect();
    assert!(!months.is_empty());
    assert!(
        months
            .iter()
            .all(|month| month.len() == 19 && month.ends_with("-01T00:00:00")),
        "{months:?}"
    );
    assert!(
        months.windows(2).all(|pair| pair[0] < pair[1]),
        "{months:?}"
    );
    let year = ask(json!({
        "metric": "paid_losses",
        "time": { "from": "2026-01-01", "to": "2026-12-31" },
        "filters": motor,
    }));
    let total: f64 = by_month
        .rows
        .iter()
        .map(|row| row[1].as_f64().unwrap())
        .sum();
    assert_eq!(year.rows.len(), 1);
    assert_eq!(year.rows[0][0].as_f64(), Some(total));
    // Motor in 2026: 500, 4000 and 250.
    assert_eq!(total, 4750.0);

    // A metric shifted in time: 2026 by the year before.
    let prior = ask(json!({
        "metric": "paid_prior_year",
        "time": { "from": "2026-01-01", "to": "2026-12-31", "granularity": "year" },
    }));
    assert_eq!(prior.rows.len(), 1);
    assert_eq!(prior.rows[0][0], "2026-01-01T00:00:00");

    // The tool gives the same answer as a document.
    scratch.write(
        "query.json",
        r#"{"metric":"paid_losses","dimensions":["loss_line"]}"#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_ppcube-metric"))
        .args([
            "compute",
            "--repository",
            &scratch.root(),
            "--line",
            LINE,
            "--version",
            VERSION,
        ])
        .arg("--query")
        .arg(scratch.path("query.json"))
        .arg("--connections")
        .arg(scratch.path("connections.yaml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), paid.to_json());
}

// scenario: P2-COMP-005
#[test]
#[ignore = "needs a running Presto with the fixture loaded; see the top of this file"]
fn metrics_are_computed_on_presto() {
    let connections = format!(
        "data_sources:\n  warehouse:\n    engine: presto\n    url: {}\n    user: ppcube-test\n    catalog: memory\n",
        url("PPCUBE_PRESTO_URL")
    );
    metrics_are_computed(&support::assets(), &connections);
}

// scenario: P2-COMP-005
#[test]
#[ignore = "needs a running Druid with the fixture loaded; see the top of this file"]
fn metrics_are_computed_on_druid() {
    let connections = format!(
        "data_sources:\n  warehouse:\n    engine: druid\n    url: {}\n    user: ppcube-test\n",
        url("PPCUBE_DRUID_URL")
    );
    // As a deployment on Druid writes its datasets: the datasource in the
    // schema `druid`, and the time column that every datasource has.
    let files: Vec<AssetFile> = support::assets()
        .into_iter()
        .map(|mut file| {
            file.text = file.text.replace("table: dw.", "table: druid.").replace(
                "- { name: paid_at, type: time, dimension: payment_date }",
                "- { name: paid_at, expr: \"{CUBE}.__time\", type: time, dimension: payment_date }",
            );
            file
        })
        .collect();
    metrics_are_computed(&files, &connections);
}
