//! Statements on running engines, compiled by the kernel.
//!
//! Not run by `cargo test`: the engines have to be there. Start a Presto
//! 0.296 and a Druid 26.0, name their URLs and run the ignored tests:
//!
//! ```sh
//! PPCUBE_PRESTO_URL=http://127.0.0.1:8080 PPCUBE_DRUID_URL=http://127.0.0.1:8888 \
//! PPCUBE_DORIS_URL=mysql://127.0.0.1:9030 \
//!   cargo test -p pp-semantic-execute --test engines -- --ignored
//! ```
//!
//! The queries read tables every installation has, so no data is loaded.

use std::sync::Arc;

use pp_cube_compile::{compile, CompileContext, Compiled, Parameter};
use pp_cube_model::{load_query, load_yaml};
use pp_semantic_execute::{execute, Connection, Engine, ExecuteError};
use serde_json::Value;

fn connection(variable: &str, engine: Engine) -> Connection {
    let url = std::env::var(variable)
        .unwrap_or_else(|_| panic!("{variable} names the URL of the engine to test on"));
    Connection::new(engine, &url, "ppcube-test").unwrap()
}

/// A count by one dimension with a filter, which is a parameter.
fn compiled(connection: &Connection, table: &str, key: &str, dimension: &str) -> Compiled {
    let model = format!(
        "cubes:\n- name: things\n  sql_table: {table}\n  data_source: system\n  dimensions:\n  - {{name: {key}, sql: '{{CUBE}}.{key}', type: string, primary_key: true}}\n  - {{name: {dimension}, sql: '{{CUBE}}.{dimension}', type: string}}\n  measures:\n  - {{name: count, type: count}}\n"
    );
    let query = format!(
        r#"{{"measures":["things.count"],"dimensions":["things.{dimension}"],"filters":[{{"member":"things.{dimension}","operator":"notEquals","values":["no such value, with a ' in it"]}}]}}"#
    );
    let context = CompileContext {
        request_id: String::new(),
        dialect: connection.dialect(),
        timezone: "UTC".into(),
        security_filters: Vec::new(),
    };
    compile(
        &Arc::new(load_yaml(&model).unwrap()),
        &load_query(&query).unwrap(),
        &context,
    )
    .unwrap()
}

fn by_hand(sql: &str, parameters: Vec<Parameter>) -> Compiled {
    Compiled {
        columns: Vec::new(),
        used_cubes: Vec::new(),
        fingerprint: [0; 32],
        sql: sql.to_owned(),
        parameters,
        session_properties: Vec::new(),
    }
}

fn number(cell: &Value) -> f64 {
    cell.as_f64()
        .or_else(|| cell.as_str()?.parse().ok())
        .unwrap_or_else(|| panic!("{cell} is not a number"))
}

/// What the kernel compiled runs, with its parameter, and gives the columns
/// the compile result names.
fn kernel_statement_runs(connection: &Connection, table: &str, key: &str, dimension: &str) {
    let compiled = compiled(connection, table, key, dimension);
    assert!(!compiled.parameters.is_empty(), "the filter is a parameter");
    let rows = execute(connection, &compiled, 100).unwrap();
    let aliases: Vec<&str> = compiled
        .columns
        .iter()
        .map(|column| column.alias.as_str())
        .collect();
    assert_eq!(rows.columns, aliases);
    assert!(!rows.rows.is_empty());
    for row in &rows.rows {
        assert!(row[0].is_string(), "{row:?}");
        assert!(number(&row[1]) >= 1.0, "{row:?}");
    }
    // One row fewer than there are is an error, not a shorter answer.
    assert_eq!(
        execute(connection, &compiled, rows.rows.len() - 1).unwrap_err(),
        ExecuteError::TooLarge
    );
}

// scenario: P1-RUN-006
#[test]
#[ignore = "needs a running Presto; see the top of this file"]
fn presto_runs_what_the_kernel_compiled() {
    let connection = connection("PPCUBE_PRESTO_URL", Engine::Presto);
    kernel_statement_runs(
        &connection,
        "system.runtime.nodes",
        "node_id",
        "node_version",
    );

    // Every kind of value arrives as what it is.
    let values = by_hand(
        "SELECT count(*) AS c FROM system.runtime.nodes WHERE ? = 'O''Neil' AND ? = 100e0 AND ? AND ? IS NULL",
        vec![
            Parameter::Text("O'Neil".to_owned()),
            Parameter::Number(100.0),
            Parameter::Bool(true),
            Parameter::Null,
        ],
    );
    let rows = execute(&connection, &values, 10).unwrap();
    assert_eq!(rows.columns, ["c"]);
    assert!(number(&rows.rows[0][0]) >= 1.0);

    // A refusal is the engine's category; Presto 0.296 files a column that
    // does not exist under syntax.
    let refused = by_hand(
        "SELECT no_such_column FROM system.runtime.nodes",
        Vec::new(),
    );
    assert_eq!(
        execute(&connection, &refused, 10).unwrap_err(),
        ExecuteError::Engine {
            name: Some("SYNTAX_ERROR".to_owned())
        }
    );
}

// scenario: P1-RUN-006
#[test]
#[ignore = "needs a running Druid; see the top of this file"]
fn druid_runs_what_the_kernel_compiled() {
    let connection = connection("PPCUBE_DRUID_URL", Engine::Druid);
    kernel_statement_runs(&connection, "sys.servers", "server", "server_type");

    let values = by_hand(
        "SELECT COUNT(*) AS c FROM sys.servers WHERE ? = 'O''Neil' AND ? = 100.0 AND ? = TRUE",
        vec![
            Parameter::Text("O'Neil".to_owned()),
            Parameter::Number(100.0),
            Parameter::Bool(true),
        ],
    );
    let rows = execute(&connection, &values, 10).unwrap();
    assert_eq!(rows.columns, ["c"]);
    assert!(number(&rows.rows[0][0]) >= 1.0);

    let refused = by_hand("SELECT no_such_column FROM sys.servers", Vec::new());
    assert_eq!(
        execute(&connection, &refused, 10).unwrap_err(),
        ExecuteError::Status(400)
    );
}

// scenario: P1-RUN-008
#[test]
#[ignore = "needs a running Doris; see the top of this file"]
fn doris_runs_what_the_kernel_compiled() {
    // Doris knows its accounts; a fresh one has `root`, without a secret.
    let url = std::env::var("PPCUBE_DORIS_URL")
        .unwrap_or_else(|_| panic!("PPCUBE_DORIS_URL names the URL of the engine to test on"));
    let connection = Connection::new(Engine::Doris, &url, "root").unwrap();
    // An account it does not know is refused by number and state.
    let stranger = Connection::new(Engine::Doris, &url, "ppcube-stranger").unwrap();
    assert_eq!(
        execute(&stranger, &by_hand("SELECT 1", Vec::new()), 10).unwrap_err(),
        ExecuteError::Engine {
            name: Some("1045 28000".to_owned())
        }
    );
    kernel_statement_runs(
        &connection,
        "information_schema.schemata",
        "SCHEMA_NAME",
        "CATALOG_NAME",
    );

    // Every kind of value arrives as what it is, through the prepared
    // protocol: none of them is in the text of the statement.
    let values = by_hand(
        "SELECT count(*) AS c FROM information_schema.schemata WHERE ? = 'O''Neil' AND ? = 100 AND ? = 0.5 AND ? AND ? IS NULL",
        vec![
            Parameter::Text("O'Neil".to_owned()),
            Parameter::Number(100.0),
            Parameter::Number(0.5),
            Parameter::Bool(true),
            Parameter::Null,
        ],
    );
    let rows = execute(&connection, &values, 10).unwrap();
    assert_eq!(rows.columns, ["c"]);
    assert!(number(&rows.rows[0][0]) >= 1.0);

    // A time and an exact decimal come as text, a whole number as a number.
    let typed = by_hand(
        "SELECT CAST('2026-01-31 12:34:56' AS DATETIME) AS t, CAST('12.50' AS DECIMAL(10,2)) AS d, CAST(7 AS BIGINT) AS n, CAST(NULL AS VARCHAR) AS z",
        Vec::new(),
    );
    let rows = execute(&connection, &typed, 10).unwrap();
    assert_eq!(rows.columns, ["t", "d", "n", "z"]);
    let row = &rows.rows[0];
    assert!(
        row[0].as_str().unwrap().starts_with("2026-01-31 12:34:56"),
        "{row:?}"
    );
    assert_eq!(number(&row[1]), 12.5);
    assert_eq!(row[2], 7);
    assert!(row[3].is_null());

    // A refusal is the protocol's number and state, never the message.
    let refused = by_hand(
        "SELECT no_such_column FROM information_schema.schemata",
        Vec::new(),
    );
    match execute(&connection, &refused, 10).unwrap_err() {
        ExecuteError::Engine { name: Some(name) } => {
            assert!(
                name.split(' ')
                    .all(|part| part.chars().all(|c| c.is_ascii_alphanumeric())),
                "{name}"
            );
            assert!(!name.contains("no_such_column"), "{name}");
        }
        other => panic!("{other:?}"),
    }
}
