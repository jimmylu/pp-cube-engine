//! Computing on a release, with a stand-in for the engine.

use std::cell::RefCell;
use std::io::Write;
use std::process::{Command, Stdio};

use pp_cube_compile::{Compiled, DialectId};
use pp_semantic_compute::{compute, ComputeError, Engines, Snapshot, MAX_ROWS};
use pp_semantic_execute::{ExecuteError, Rows};
use pp_semantic_metric::{parse, ColumnKind, MetricQuery, RefusalCode};
use pp_semantic_release::Repository;
use serde_json::{json, Value};

mod support;
use support::{assets, Scratch, LINE, VERSION};

fn query(document: Value) -> MetricQuery {
    parse(&document.to_string()).unwrap_or_else(|refusal| panic!("{refusal}"))
}

type Answering = dyn Fn(&Compiled) -> Result<Rows, ExecuteError>;

/// An engine that answers what a test tells it to, and keeps what it was asked.
struct StandIn<'a> {
    dialect: Option<DialectId>,
    answer: &'a Answering,
    asked: RefCell<Vec<(String, Compiled, usize)>>,
}

impl<'a> StandIn<'a> {
    fn new(dialect: DialectId, answer: &'a Answering) -> Self {
        StandIn {
            dialect: Some(dialect),
            answer,
            asked: RefCell::new(Vec::new()),
        }
    }
}

impl Engines for StandIn<'_> {
    fn dialect(&self, data_source: &str) -> Option<DialectId> {
        self.dialect.filter(|_| data_source == "warehouse")
    }

    fn run(
        &self,
        data_source: &str,
        compiled: &Compiled,
        max_rows: usize,
    ) -> Result<Rows, ExecuteError> {
        self.asked
            .borrow_mut()
            .push((data_source.to_owned(), compiled.clone(), max_rows));
        (self.answer)(compiled)
    }
}

/// Rows under the aliases the statement was compiled with, the columns
/// given by member in the order the engine returns them.
fn rows(compiled: &Compiled, members: &[&str], data: Value) -> Rows {
    Rows {
        columns: members
            .iter()
            .map(|member| {
                compiled
                    .columns
                    .iter()
                    .find(|column| column.member == *member)
                    .unwrap_or_else(|| panic!("{member} in {:?}", compiled.columns))
                    .alias
                    .clone()
            })
            .collect(),
        rows: serde_json::from_value(data).unwrap(),
    }
}

const BY_LINE_AND_MONTH: &[&str] = &[
    "paid_claims.m_paid",
    "paid_claims.paid_at",
    "paid_claims.line_of_business",
];

// scenario: P2-COMP-001
#[test]
fn a_release_is_opened_whole_and_held_to_its_record() {
    let scratch = Scratch::released(&assets());
    let snapshot = scratch.snapshot();
    assert_eq!(
        (snapshot.line.as_str(), snapshot.version.as_str()),
        (LINE, VERSION)
    );
    let record: Value = serde_json::from_str(
        &scratch
            .repository()
            .read("claims/releases/v1/release.json")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(record["model"]["digest"], snapshot.model_digest.as_str());
    assert_eq!(
        record["bindings"]["digest"],
        snapshot.bindings_digest.as_str()
    );
    assert!(snapshot.bindings.metrics.contains_key("paid_losses"));
    assert_eq!(snapshot.model.views.len(), 1);

    let refused = |scratch: &Scratch, version: &str| match Snapshot::open(
        &scratch.repository(),
        LINE,
        version,
    ) {
        Err(ComputeError::Release(message)) => message,
        other => panic!("{other:?}"),
    };
    // A name that is not one a release can have is not looked for: it
    // would be a path out of the business line, or out of the repository.
    scratch.write("elsewhere/models/v1/manifest.json", "{}");
    for (line, version) in [
        ("..", VERSION),
        ("claims/../elsewhere", VERSION),
        ("/etc", VERSION),
        ("Claims", VERSION),
        ("", VERSION),
        ("claims/a/b/c", VERSION),
        (LINE, ".."),
        (LINE, "v1/../../../elsewhere/models/v1"),
        (LINE, "../v1"),
        (LINE, ""),
        (LINE, ".hidden"),
    ] {
        match Snapshot::open(&scratch.repository(), line, version) {
            Err(ComputeError::Release(message)) => assert!(
                message.ends_with("is not a name a release can have"),
                "{line:?} {version:?}: {message}"
            ),
            other => panic!("{line:?} {version:?}: {other:?}"),
        }
    }
    // A version that is not there, and one that is not complete: the
    // manifest is what a release writes last.
    assert!(refused(&scratch, "v2").contains("`claims/v2` has no model manifest"));
    let manifest = scratch.path("claims/models/v1/manifest.json");
    let kept = std::fs::read_to_string(&manifest).unwrap();
    std::fs::remove_file(&manifest).unwrap();
    assert!(refused(&scratch, VERSION).contains("not there or not complete"));
    scratch.write("claims/models/v1/manifest.json", &kept);
    scratch.snapshot();

    // What was changed after the release is not computed on.
    for (key, change, what) in [
        (
            "claims/releases/v1/bindings.json",
            (r#""priority": 0"#, r#""priority": 9"#),
            "binding file of `claims/v1` is not the one its record names",
        ),
        (
            "claims/models/v1/cubes/payment_rows.yml",
            ("sum", "max"),
            "model of `claims/v1` is not the one its record names",
        ),
        (
            "claims/models/v1/manifest.json",
            ("sha256:", "sha256:0"),
            "name different models",
        ),
    ] {
        let again = Scratch::released(&assets());
        let text = std::fs::read_to_string(again.path(key)).unwrap();
        assert!(text.contains(change.0), "{key}");
        again.write(key, &text.replacen(change.0, change.1, 1));
        let message = refused(&again, VERSION);
        assert!(message.contains(what), "{key}: {message}");
    }
    // Text that is not a model, and a missing record.
    let again = Scratch::released(&assets());
    again.write("claims/models/v1/cubes/payment_rows.yml", "cubes: [");
    assert!(refused(&again, VERSION).contains("is not a Cube model"));
    let again = Scratch::released(&assets());
    std::fs::remove_file(again.path("claims/releases/v1/release.json")).unwrap();
    assert!(refused(&again, VERSION).contains("has no record"));
}

// scenario: P2-COMP-002
#[test]
fn an_answer_is_the_rows_by_dimension_and_metric_with_what_they_rest_on() {
    let scratch = Scratch::released(&assets());
    let snapshot = scratch.snapshot();
    let asked = query(json!({
        "metric": "paid_losses",
        "dimensions": ["loss_line"],
        "time": { "from": "2026-01-01", "to": "2026-12-31", "granularity": "month" },
        "filters": [{ "dimension": "payment_kind", "operator": "equals", "values": ["INDEMNITY"] }],
    }));

    // As Presto answers: its own order of columns, a time with a space and
    // fractions, a decimal as text. And as Druid does: an instant with a zone.
    let presto = |compiled: &Compiled| {
        Ok(rows(
            compiled,
            BY_LINE_AND_MONTH,
            json!([
                ["500.00", "2026-01-01 00:00:00.000", "MOTOR"],
                [3000, "2026-01-01 00:00:00.000", "LIABILITY"],
                [null, "2026-02-01 00:00:00.000", null],
            ]),
        ))
    };
    let druid = |compiled: &Compiled| {
        Ok(rows(
            compiled,
            BY_LINE_AND_MONTH,
            json!([
                [500.0, "2026-01-01T00:00:00.000Z", "MOTOR"],
                [3000, "2026-01-01T00:00:00.000Z", "LIABILITY"],
                [null, "2026-02-01T00:00:00.000Z", null],
            ]),
        ))
    };
    let expected = json!([
        ["MOTOR", "2026-01-01T00:00:00", 500.0],
        ["LIABILITY", "2026-01-01T00:00:00", 3000],
        [null, "2026-02-01T00:00:00", null],
    ]);
    let mut answers = Vec::new();
    for (dialect, answering) in [
        (DialectId::Presto, &presto as &Answering),
        (DialectId::Druid, &druid as &Answering),
    ] {
        let engine = StandIn::new(dialect, answering);
        let answer = compute(&snapshot, &asked, &engine).unwrap_or_else(|error| panic!("{error}"));
        // The columns are what the caller asked by, in the order of the plan.
        let columns: Vec<(&str, ColumnKind)> = answer
            .columns
            .iter()
            .map(|column| (column.id.as_str(), column.kind))
            .collect();
        assert_eq!(
            columns,
            [
                ("loss_line", ColumnKind::Dimension),
                ("payment_date", ColumnKind::Time),
                ("paid_losses", ColumnKind::Metric),
            ]
        );
        assert_eq!(
            serde_json::to_value(&answer.rows).unwrap(),
            expected,
            "{dialect:?}"
        );

        // One statement went to the data source of the implementation, the
        // value of the filter beside the SQL and not in it.
        let asked_of = engine.asked.borrow();
        let (data_source, compiled, max_rows) = &asked_of[0];
        assert_eq!(
            (asked_of.len(), data_source.as_str(), *max_rows),
            (1, "warehouse", MAX_ROWS)
        );
        assert!(!compiled.sql.contains("INDEMNITY"), "{}", compiled.sql);
        assert!(!compiled.parameters.is_empty());

        let basis = &answer.basis;
        assert_eq!(basis.statement.engine, dialect.name());
        assert_eq!(basis.statement.parameters, compiled.parameters.len());
        assert_eq!(basis.statement.fingerprint.len(), 64);
        assert!(basis.statement.sql_digest.starts_with("sha256:"));
        assert_eq!(basis.release.model_digest, snapshot.model_digest);
        assert_eq!(basis.implementation.technical_metric, "m_paid");
        assert_eq!(basis.query, asked);
        answers.push(answer);
    }
    // Two engines, two statements; one answer.
    assert_eq!(answers[0].rows, answers[1].rows);
    assert_ne!(
        answers[0].basis.statement.sql_digest,
        answers[1].basis.statement.sql_digest
    );

    // A limit is the most rows the engine may give.
    let mut limited = asked.clone();
    limited.limit = Some(2);
    let engine = StandIn::new(DialectId::Presto, &|compiled| {
        Ok(rows(compiled, BY_LINE_AND_MONTH, json!([])))
    });
    let answer = compute(&snapshot, &limited, &engine).unwrap();
    assert_eq!(engine.asked.borrow()[0].2, 2);
    assert!(answer.rows.is_empty());

    // The basis, but for what differs with the build of the kernel.
    let mut document: Value = serde_json::from_str(&answers[0].to_json()).unwrap();
    for (place, key) in [
        ("release", "model_digest"),
        ("release", "bindings_digest"),
        ("statement", "fingerprint"),
        ("statement", "sql_digest"),
    ] {
        let value = &mut document["basis"][place][key];
        assert!(value.as_str().is_some_and(|text| text.len() >= 64));
        *value = "…".into();
    }
    insta::assert_snapshot!("answer", format!("{document:#}"));
}

// scenario: P2-COMP-003
#[test]
fn what_cannot_be_computed_says_which_step_failed_and_nothing_of_the_engine() {
    let scratch = Scratch::released(&assets());
    let snapshot = scratch.snapshot();
    let asked = query(json!({
        "metric": "paid_losses",
        "dimensions": ["loss_line"],
        "time": { "from": "2026-01-01", "to": "2026-12-31", "granularity": "month" },
    }));
    let never = |_: &Compiled| -> Result<Rows, ExecuteError> { panic!("nothing is asked") };

    // A query that is refused reaches no engine.
    let engine = StandIn::new(DialectId::Presto, &never);
    for (document, code) in [
        (json!({ "metric": "no_such" }), RefusalCode::UnknownMetric),
        (
            json!({ "metric": "paid_year_to_date" }),
            RefusalCode::NoImplementation,
        ),
    ] {
        match compute(&snapshot, &query(document), &engine) {
            Err(ComputeError::Refused(refusal)) => assert_eq!(refusal.code, code),
            other => panic!("{other:?}"),
        }
    }
    // No connection for the data source: nothing is compiled or asked.
    let mut nowhere = StandIn::new(DialectId::Presto, &never);
    nowhere.dialect = None;
    let error = compute(&snapshot, &asked, &nowhere).unwrap_err();
    assert_eq!(error, ComputeError::NoConnection("warehouse".to_owned()));
    assert_eq!(
        error.to_string(),
        "There is no connection for the data source `warehouse`"
    );

    // The engine's failure is passed on by its kind.
    for failure in [
        ExecuteError::Unreachable,
        ExecuteError::Timeout,
        ExecuteError::Status(500),
        ExecuteError::Engine {
            name: Some("SYNTAX_ERROR".to_owned()),
        },
        ExecuteError::TooLarge,
        ExecuteError::Unsupported("doris".to_owned()),
    ] {
        let failing = failure.clone();
        let answering = move |_: &Compiled| Err(failing.clone());
        let engine = StandIn::new(DialectId::Presto, &answering);
        let error = compute(&snapshot, &asked, &engine).unwrap_err();
        assert_eq!(error, ComputeError::Execute(failure));
        let text = error.to_string();
        assert!(text.starts_with("The statement gave no rows: "), "{text}");
        assert!(!text.to_lowercase().contains("select"), "{text}");
    }

    // Rows that are not the answer of the statement are not passed on.
    type Wrong<'a> = (&'a [&'a str], Value, &'a str);
    let wrong: [Wrong<'_>; 5] = [
        (
            &["paid_claims.m_paid", "paid_claims.paid_at"],
            json!([[1, "2026-01-01 00:00:00.000"]]),
            "a compiled column is missing",
        ),
        (
            BY_LINE_AND_MONTH,
            json!([[1, "2026-01-01 00:00:00.000"]]),
            "a row is shorter than its columns",
        ),
        (
            BY_LINE_AND_MONTH,
            json!([[1, "January", "MOTOR"]]),
            "a time is not a time",
        ),
        (
            BY_LINE_AND_MONTH,
            json!([[1, 20260101, "MOTOR"]]),
            "a time is not a time",
        ),
        (
            BY_LINE_AND_MONTH,
            json!([["much", "2026-01-01 00:00:00.000", "MOTOR"]]),
            "a value is not a number",
        ),
    ];
    for (members, data, what) in wrong {
        let answering = move |compiled: &Compiled| Ok(rows(compiled, members, data.clone()));
        let engine = StandIn::new(DialectId::Presto, &answering);
        assert_eq!(
            compute(&snapshot, &asked, &engine).unwrap_err(),
            ComputeError::Answer(what)
        );
    }
    // An engine that names its columns in capitals is still understood.
    let shouting = |compiled: &Compiled| {
        let mut answer = rows(
            compiled,
            BY_LINE_AND_MONTH,
            json!([[1, "2026-01-01 00:00:00.000", "MOTOR"]]),
        );
        answer
            .columns
            .iter_mut()
            .for_each(|name| *name = name.to_uppercase());
        Ok(answer)
    };
    compute(
        &snapshot,
        &asked,
        &StandIn::new(DialectId::Presto, &shouting),
    )
    .unwrap();
}

fn tool(arguments: &[&str], input: Option<&str>) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ppcube-metric"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.unwrap_or("").as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

// scenario: P2-COMP-004
#[test]
fn the_tool_plans_and_computes_on_a_release_of_the_repository() {
    let scratch = Scratch::released(&assets());
    // The arguments outlive the closures that build them.
    let root: &'static str = Box::leak(scratch.root().into_boxed_str());
    let asked = r#"{"metric":"paid_losses","dimensions":["loss_line"]}"#;
    scratch.write("query.json", asked);
    let file = scratch.path("query.json").to_string_lossy().into_owned();
    let on = |command: &'static str, version: &'static str| {
        vec![
            command,
            "--repository",
            root,
            "--line",
            LINE,
            "--version",
            version,
        ]
    };
    let with = |mut arguments: Vec<&'static str>, more: &[&'static str]| {
        arguments.extend_from_slice(more);
        arguments
    };
    let file: &'static str = Box::leak(file.into_boxed_str());

    // A plan, from a file and from standard input, without an engine.
    let (code, out, error) = tool(&with(on("plan", VERSION), &["--query", file]), None);
    assert_eq!(code, 0, "{error}");
    let plan: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(plan["implementation"]["technical_metric"], "m_paid");
    assert_eq!(plan["query"]["measures"], json!(["paid_claims.m_paid"]));
    let (code, piped, _) = tool(&with(on("plan", VERSION), &["--query", "-"]), Some(asked));
    assert_eq!((code, piped), (0, out));

    // A refusal is a document on the error stream.
    let (code, out, error) = tool(
        &with(on("plan", VERSION), &["--query", "-"]),
        Some(r#"{"metric":"paid_year_to_date"}"#),
    );
    assert_eq!((code, out.as_str()), (1, ""));
    let refusal: Value = serde_json::from_str(&error).unwrap();
    assert_eq!(refusal["code"], "no_implementation");
    assert_eq!(
        refusal["considered"][0]["reasons"][0]["code"],
        "period_required"
    );
    let (code, _, error) = tool(&with(on("plan", VERSION), &["--query", "-"]), Some("{"));
    assert_eq!(code, 1);
    assert_eq!(
        serde_json::from_str::<Value>(&error).unwrap()["code"],
        "invalid_query"
    );

    // A release that is not there; a query file that is not there.
    let (code, _, error) = tool(&with(on("plan", "v9"), &["--query", file]), None);
    assert_eq!(code, 1);
    assert!(
        error.contains("`claims/v9` has no model manifest"),
        "{error}"
    );
    let (code, _, error) = tool(&with(on("plan", VERSION), &["--query", "none.json"]), None);
    assert_eq!(code, 1);
    assert!(error.contains("cannot be read"), "{error}");

    // Computing where no engine answers says so, and prints no answer.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    scratch.write(
        "connections.yaml",
        &format!("data_sources:\n  warehouse:\n    engine: presto\n    url: http://{address}\n    user: u\n    catalog: memory\n"),
    );
    let connections: &'static str = Box::leak(
        scratch
            .path("connections.yaml")
            .to_string_lossy()
            .into_owned()
            .into_boxed_str(),
    );
    let (code, out, error) = tool(
        &with(
            on("compute", VERSION),
            &["--query", file, "--connections", connections],
        ),
        None,
    );
    assert_eq!((code, out.as_str()), (1, ""), "{error}");
    assert!(
        error.contains("The statement gave no rows: the engine could not be reached"),
        "{error}"
    );
    // A connection file without the data source.
    scratch.write("connections.yaml", "data_sources:\n  elsewhere:\n    engine: druid\n    url: http://127.0.0.1:1\n    user: u\n");
    let (code, _, error) = tool(
        &with(
            on("compute", VERSION),
            &["--query", file, "--connections", connections],
        ),
        None,
    );
    assert_eq!(code, 1);
    assert!(
        error.contains("no connection for the data source `warehouse`"),
        "{error}"
    );

    for arguments in [
        vec![],
        vec!["answer"],
        on("plan", VERSION),
        with(
            on("plan", VERSION),
            &["--query", file, "--connections", connections],
        ),
        with(on("compute", VERSION), &["--query", file]),
        with(on("plan", VERSION), &["--query", file, "--query", file]),
        with(on("plan", VERSION), &["--query"]),
        with(on("plan", VERSION), &["--query", file, "--force"]),
    ] {
        let (code, out, error) = tool(&arguments, None);
        assert_eq!((code, out.as_str()), (2, ""), "{arguments:?}");
        assert!(error.contains("usage:"), "{arguments:?}");
    }
}
