//! The data checks without an engine: what is planned, how answers are
//! judged, and what the report and the tool say.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use pp_cube_compile::{compile, CompileContext, DialectId};
use pp_cube_model::load_query;
use pp_semantic_check::{evaluate, plan, run_with, CheckKind, Expectation, Outcome, Plan, Report};
use pp_semantic_execute::Rows;
use pp_semantic_model::Period;
use pp_semantic_release::{
    assets_digest, build_checked, catalogue, AssetFile, Checks, ReleaseError,
};
use serde_json::{json, Value};

mod support;
use support::assets;

fn period() -> Period {
    Period {
        from: "2026-01-01".to_owned(),
        to: "2026-06-30".to_owned(),
    }
}

fn planned(files: &[AssetFile]) -> Plan {
    plan(&catalogue(files).unwrap(), &period()).unwrap_or_else(|findings| panic!("{findings:#?}"))
}

fn changed(path: &str, from: &str, to: &str) -> Vec<AssetFile> {
    let mut files = assets();
    let file = files.iter_mut().find(|file| file.path == path).unwrap();
    assert!(file.text.contains(from), "{from} in {path}");
    file.text = file.text.replace(from, to);
    files
}

fn rows(columns: &[&str], data: Value) -> Rows {
    Rows {
        columns: columns.iter().map(|name| (*name).to_owned()).collect(),
        rows: serde_json::from_value(data).unwrap(),
    }
}

// scenario: P1-CHK-001
#[test]
fn the_plan_says_what_would_be_asked_and_reaches_no_engine() {
    let plan = planned(&assets());
    let count = |kind| {
        plan.checks
            .iter()
            .filter(|check| check.kind == kind)
            .count()
    };
    // Eleven technical metrics; four datasets; three rows of the baseline
    // within the coverage; one alternative.
    assert_eq!(count(CheckKind::DryRun), 11);
    assert_eq!(count(CheckKind::Grain), 4);
    assert_eq!(count(CheckKind::Baseline), 3);
    assert_eq!(count(CheckKind::Primary), 1);
    // Every join of these assets goes to a grain, which is asked once.
    assert_eq!(count(CheckKind::JoinKey), 0);
    let mut ids: Vec<&str> = plan.checks.iter().map(|check| check.id.as_str()).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "an id names one check");
    assert!(plan.checks.iter().all(|check| check.not_planned.is_none()));

    // The model the questions are compiled on counts rows; the released one does not.
    assert!(plan.model.cubes.iter().all(|cube| cube
        .measures
        .iter()
        .any(|measure| measure.name == pp_semantic_check::ROWS)));

    // A grain is asked within the period where the dataset has a time field,
    // and over all rows where it has none.
    let check = |id: &str| plan.checks.iter().find(|check| check.id == id).unwrap();
    let payments = check("grain:datasets/payment_rows");
    assert_eq!(payments.period, Some(period()));
    assert_eq!(payments.expectation, Expectation::NoRows);
    assert_eq!(
        payments.questions[0].query,
        json!({
            "measures": ["payment_rows.check__rows"],
            "dimensions": ["payment_rows.payment_id"],
            "filters": [{ "member": "payment_rows.check__rows", "operator": "gt", "values": ["1"] }],
            "limit": 1,
            "timeDimensions": [{ "dimension": "payment_rows.paid_at", "dateRange": ["2026-01-01", "2026-06-30"] }],
        })
    );
    assert_eq!(payments.questions[0].data_source, "warehouse");
    assert_eq!(check("grain:datasets/claim_rows").period, None);

    // A row of the baseline is asked by its own period and its slice, through
    // the view's field for the dimension; the row outside the coverage is not.
    let motor = check("baseline:technical-metrics/m_indemnity_severity:1");
    assert_eq!(
        motor.expectation,
        Expectation::Value {
            expected: 2250.0,
            tolerance: 0.001
        }
    );
    assert_eq!(
        motor.questions[0].query,
        json!({
            "measures": ["paid_claims.m_indemnity_severity"],
            "timeDimensions": [{ "dimension": "paid_claims.paid_at", "dateRange": ["2026-01-01", "2026-12-31"] }],
            "filters": [{ "member": "paid_claims.line_of_business", "operator": "equals", "values": ["MOTOR"] }],
        })
    );
    assert!(
        check("baseline:technical-metrics/m_indemnity_severity:3").questions[0]
            .query
            .get("filters")
            .is_none()
    );
    assert!(!plan
        .checks
        .iter()
        .any(|check| check.id.ends_with("m_indemnity_severity:4")));

    // An alternative is asked beside its primary, over the days both have.
    let again = check("primary:technical-metrics/m_paid_again");
    assert_eq!(again.period, Some(period()));
    assert_eq!(again.questions.len(), 2);
    assert_eq!(
        again.questions[0].query["measures"],
        json!(["paid_claims.m_paid"])
    );
    assert_eq!(
        again.questions[1].query["measures"],
        json!(["paid_claims.m_paid_again"])
    );
    assert!(matches!(again.expectation, Expectation::Agree { tolerance } if tolerance < 1e-6));

    // Every question compiles on the plan's model, for each engine: but one,
    // which Druid would answer without its zero and the kernel refuses there.
    let model = Arc::new(plan.model.clone());
    for question in plan.checks.iter().flat_map(|check| &check.questions) {
        let query = load_query(&question.query.to_string()).unwrap();
        for dialect in [DialectId::Presto, DialectId::Doris, DialectId::Druid] {
            let context = CompileContext {
                request_id: String::new(),
                dialect,
                timezone: "UTC".into(),
                security_filters: Vec::new(),
            };
            let asked = compile(&model, &query, &context);
            let refused = dialect == DialectId::Druid
                && question.query.to_string().contains("m_paid_after_expenses");
            match asked {
                Err(error) if refused => assert!(
                    error
                        .to_string()
                        .contains("another value where a filtered sum has none"),
                    "{error}"
                ),
                Err(error) => panic!("{dialect:?} {}: {error}", question.query),
                Ok(_) => assert!(!refused, "{}", question.query),
            }
        }
    }

    // The same assets and days give the same plan.
    assert_eq!(planned(&assets()), plan);
    let text: String = plan
        .checks
        .iter()
        .map(|check| {
            let asked: String = check
                .questions
                .iter()
                .map(|question| format!("  on {}: {}\n", question.data_source, question.query))
                .collect();
            format!("{}\n  {}\n{asked}", check.id, check.about)
        })
        .collect();
    insta::assert_snapshot!("plan", text);
}

// scenario: P1-CHK-002
#[test]
fn what_is_planned_follows_the_assets() {
    let ids = |files: &[AssetFile]| -> Vec<String> {
        planned(files)
            .checks
            .into_iter()
            .map(|check| check.id)
            .collect()
    };
    // A join to a key that is not the target's grain is a check of its own.
    let files = changed(
        "datasets/payment_rows.yaml",
        "on: [{ field: claim_id, to_field: claim_id }]",
        "on: [{ field: claim_id, to_field: policy_id }]",
    );
    let plan = planned(&files);
    let join = plan
        .checks
        .iter()
        .find(|check| check.id == "join_key:datasets/payment_rows->claim_rows")
        .unwrap();
    assert_eq!(join.period, None, "the whole of the target");
    assert_eq!(
        join.questions[0].query["dimensions"],
        json!(["claim_rows.policy_id"])
    );
    assert_eq!(
        join.about,
        "the join of `payment_rows` to `claim_rows` meets one row: (policy_id) identifies one row of `claim_rows`"
    );
    // One to one is checked from both ends.
    let files = changed(
        "datasets/claim_rows.yaml",
        "relationship: many_to_one",
        "relationship: one_to_one",
    );
    let found = ids(&files);
    assert!(
        found.contains(&"join_key:datasets/claim_rows->policy_rows:source".to_owned()),
        "{found:#?}"
    );

    // No days in common, and no value in common: said, not passed over.
    let files = changed(
        "technical-metrics/m_paid_again.yaml",
        "coverage: { from: 2025-07-01 }",
        "coverage: { from: 2026-07-01 }",
    );
    let plan = planned(&files);
    let again = plan
        .checks
        .iter()
        .find(|check| check.kind == CheckKind::Primary)
        .unwrap();
    assert!(again
        .not_planned
        .as_deref()
        .unwrap()
        .contains("no day in common"));
    let files = changed(
        "technical-metrics/m_paid_again.yaml",
        "coverage: { from: 2025-07-01 }",
        "coverage: { from: 2025-07-01, scope: { loss_line: [MOTOR, PROPERTY] } }",
    );
    let plan = planned(&files);
    let again = plan
        .checks
        .iter()
        .find(|check| check.kind == CheckKind::Primary)
        .unwrap();
    assert_eq!(again.not_planned, None);
    for question in &again.questions {
        assert_eq!(
            question.query["filters"],
            json!([{ "member": "paid_claims.line_of_business", "operator": "equals", "values": ["MOTOR", "PROPERTY"] }])
        );
    }

    // An approximate alternative agrees within its own tolerance.
    let files = changed(
        "technical-metrics/m_paid_again.yaml",
        "exactness: exact",
        "exactness: approximate, tolerance: 0.02",
    );
    let plan = planned(&files);
    let again = plan
        .checks
        .iter()
        .find(|check| check.kind == CheckKind::Primary)
        .unwrap();
    assert_eq!(again.expectation, Expectation::Agree { tolerance: 0.02 });

    // Assets that do not hold together have no plan; the findings are the answer.
    let files = changed(
        "technical-metrics/m_paid_again.yaml",
        "input: paid",
        "input: paid_sum",
    );
    let findings = plan_of(&files).unwrap_err();
    assert_eq!(findings[0].issue.rule, "unresolved");
    // The name the checks count rows under is theirs.
    let files = changed(
        "datasets/claim_rows.yaml",
        "- { name: claim_count, agg: count, additivity: additive }",
        "- { name: claim_count, agg: count, additivity: additive }\n  - { name: check__rows, agg: count, additivity: additive }",
    );
    assert_eq!(plan_of(&files).unwrap_err()[0].issue.rule, "name_taken");
}

fn plan_of(files: &[AssetFile]) -> Result<Plan, Vec<pp_semantic_model::Finding>> {
    plan(&catalogue(files).unwrap(), &period())
}

// scenario: P1-CHK-003
#[test]
fn an_answer_is_judged_by_what_the_check_expects() {
    let plan = planned(&assets());
    let check = |id: &str| plan.checks.iter().find(|check| check.id == id).unwrap();
    let judged = |id: &str, answers: &[Rows]| evaluate(check(id), answers);

    // A key: no row passes; a row is the key that repeats.
    let grain = "grain:datasets/payment_rows";
    assert_eq!(
        judged(grain, &[rows(&["k", "n"], json!([]))]).0,
        Outcome::Passed
    );
    assert_eq!(
        judged(grain, &[rows(&["k", "n"], json!([[7, 2]]))]),
        (Outcome::Failed, "(7) occurs 2 times".to_owned())
    );
    assert_eq!(
        judged(grain, &[rows(&["a", "b", "n"], json!([["x", null, "3"]]))]).1,
        "(x, null) occurs 3 times"
    );

    // A value of a baseline, within the tolerance as a fraction of it.
    let motor = "baseline:technical-metrics/m_indemnity_severity:1";
    for (cell, outcome) in [
        (json!(2250), Outcome::Passed),
        (json!(2250.0), Outcome::Passed),
        (json!("2250.00"), Outcome::Passed),
        (json!(2252.25), Outcome::Passed),
        (json!(2247.75), Outcome::Passed),
        (json!(2252.3), Outcome::Failed),
        (json!(2200), Outcome::Failed),
        (json!(null), Outcome::Failed),
        (json!("many"), Outcome::Failed),
    ] {
        assert_eq!(
            judged(motor, &[rows(&["v"], json!([[cell]]))]).0,
            outcome,
            "{cell}"
        );
    }
    assert_eq!(
        judged(motor, &[rows(&["v"], json!([[2200]]))]).1,
        "2200 where 2250 is expected, a difference of -50 and more than the tolerance of 0.001"
    );
    assert_eq!(
        judged(motor, &[rows(&["v"], json!([[null]]))]).1,
        "no value where 2250 is expected"
    );
    assert_eq!(
        judged(motor, &[rows(&["v"], json!([]))]).1,
        "0 rows where one value is expected"
    );
    assert_eq!(
        judged(motor, &[rows(&["v"], json!([[1], [2]]))]).0,
        Outcome::Failed
    );

    // Two answers by month, in either engine's writing of a month.
    let again = "primary:technical-metrics/m_paid_again";
    let primary = rows(
        &["m", "v"],
        json!([
            ["2026-01-01 00:00:00.000", 3000.0],
            ["2026-02-01 00:00:00.000", 400],
            ["2026-04-01 00:00:00.000", null]
        ]),
    );
    let same = rows(
        &["m", "v"],
        json!([
            ["2026-01-01T00:00:00.000Z", 3000],
            ["2026-02-01T00:00:00.000Z", "400.0"],
            ["2026-04-01T00:00:00.000Z", null]
        ]),
    );
    assert_eq!(
        judged(again, &[primary.clone(), same]),
        (Outcome::Passed, String::new())
    );
    let other = rows(
        &["m", "v"],
        json!([
            ["2026-01-01T00:00:00.000Z", 2900],
            ["2026-03-01T00:00:00.000Z", 5],
            ["2026-04-01T00:00:00.000Z", 1]
        ]),
    );
    assert_eq!(
        judged(again, &[primary.clone(), other]),
        (
            Outcome::Failed,
            "2026-01: 2900 where the primary has 3000; 2026-02: no row, the primary has one; 2026-04: 1 where the primary has no value; and 1 more".to_owned()
        )
    );
    let untimed = rows(&["m", "v"], json!([[1, 2]]));
    assert_eq!(
        judged(again, &[primary.clone(), untimed]).1,
        "a row without a month"
    );
    // One answer where two were asked for shows nothing.
    assert_eq!(judged(again, &[primary]).0, Outcome::NotRun);

    // A dry run passes when there is an answer, whatever it holds.
    assert_eq!(
        judged(
            "dry_run:technical-metrics/m_paid",
            &[rows(&["m", "v"], json!([]))]
        )
        .0,
        Outcome::Passed
    );

    // Where zero is expected, zero is.
    let mut zero = check(motor).clone();
    zero.expectation = Expectation::Value {
        expected: 0.0,
        tolerance: 0.5,
    };
    assert_eq!(
        evaluate(&zero, &[rows(&["v"], json!([[0]]))]).0,
        Outcome::Passed
    );
    assert_eq!(
        evaluate(&zero, &[rows(&["v"], json!([[0.01]]))]).0,
        Outcome::Failed
    );
}

// scenario: P1-CHK-004
#[test]
fn the_report_says_how_each_check_ended_and_what_was_checked() {
    let files = assets();
    let plan = planned(&files);
    let mut asked = Vec::new();
    // An engine that answers as the fixture would, but for one key and one
    // data source it cannot reach.
    let reported = run_with(&plan, &mut |model, question| {
        assert!(model.cubes.iter().any(|cube| cube.name == "payment_rows"));
        let measures = question.query["measures"].to_string();
        asked.push(measures.clone());
        if measures.contains("claim_rows.check__rows") {
            return Ok(rows(&["k", "n"], json!([[4, 2]])));
        }
        if measures.contains("product_rows.check__rows") {
            return Err("the engine could not be reached".to_owned());
        }
        if measures.contains("check__rows") {
            return Ok(rows(&["k", "n"], json!([])));
        }
        if measures.contains("m_indemnity_severity") && question.query.get("limit").is_none() {
            let expected = match question.query["filters"][0]["values"][0].as_str() {
                Some("MOTOR") => 2250,
                Some("LIABILITY") => 3000,
                _ => 1950,
            };
            return Ok(rows(&["v"], json!([[expected]])));
        }
        Ok(rows(
            &["m", "v"],
            json!([["2026-01-01 00:00:00.000", 3000]]),
        ))
    });
    assert_eq!(
        asked.len(),
        plan.checks.len() + 1,
        "one question a check, and two for the comparison"
    );
    let report = Report::new(assets_digest(&files), period(), reported);
    assert_eq!((report.passed, report.failed, report.not_run), (17, 1, 1));
    assert!(!report.all_passed());
    let of = |id: &str| report.checks.iter().find(|check| check.id == id).unwrap();
    let failed = of("grain:datasets/claim_rows");
    assert_eq!(
        (failed.outcome, failed.detail.as_str()),
        (Outcome::Failed, "(4) occurs 2 times")
    );
    let not_run = of("grain:datasets/product_rows");
    assert_eq!(
        (not_run.outcome, not_run.detail.as_str()),
        (Outcome::NotRun, "the engine could not be reached")
    );
    assert_eq!(
        of("primary:technical-metrics/m_paid_again").data_sources,
        ["warehouse"]
    );

    // As a document: what was checked, over which days, and each check.
    let document: Value = serde_json::from_str(&report.to_json()).unwrap();
    assert_eq!(document["schema"], 1);
    assert_eq!(document["assets"], assets_digest(&files));
    assert_eq!(
        document["period"],
        json!({ "from": "2026-01-01", "to": "2026-06-30" })
    );
    assert_eq!(document["checks"].as_array().unwrap().len(), 19);
    let first = &document["checks"][0];
    assert_eq!(first["kind"], "dry_run");
    assert_eq!(first["outcome"], "passed");
    assert!(
        first.get("detail").is_none(),
        "nothing to say of a check that passed"
    );

    // The digest is of the files: another text, another digest; another order, the same.
    let mut reordered = files.clone();
    reordered.reverse();
    assert_eq!(assets_digest(&reordered), assets_digest(&files));
    let other = changed("baselines/severity_2026.yaml", "value: 1950", "value: 1951");
    assert_ne!(assets_digest(&other), assets_digest(&files));

    // Every check passed is the one case that is all passed; none is not.
    let all = run_with(&plan, &mut |_, question| {
        let expected = match (
            question.query.get("limit").is_some(),
            question.query["filters"][0]["values"][0].as_str(),
        ) {
            (true, _) => return Ok(rows(&["k", "n"], json!([]))),
            (false, Some("MOTOR")) => 2250,
            (false, Some("LIABILITY")) => 3000,
            (false, _) => 1950,
        };
        Ok(rows(
            &["m", "v"],
            json!([["2026-01-01 00:00:00.000", expected]]),
        ))
    });
    assert!(Report::new(String::new(), period(), all).all_passed());
    assert!(!Report::new(String::new(), period(), Vec::new()).all_passed());

    // What could not be asked is in the report as that.
    let files = changed(
        "technical-metrics/m_paid_again.yaml",
        "coverage: { from: 2025-07-01 }",
        "coverage: { from: 2026-07-01 }",
    );
    let reported = run_with(&planned(&files), &mut |_, _| {
        Ok(rows(&["k", "n"], json!([])))
    });
    let again = reported
        .iter()
        .find(|check| check.kind == CheckKind::Primary)
        .unwrap();
    assert_eq!(again.outcome, Outcome::NotRun);
    assert!(again.detail.contains("no day in common"));
}

// scenario: P1-REL-007
#[test]
fn a_release_takes_the_report_as_the_checks_write_it() {
    let files = assets();
    // The key checks are answered with no rows; nothing else is answered.
    let reported = run_with(&planned(&files), &mut |_, question| {
        if question.query.to_string().contains("check__rows") {
            Ok(rows(&[], json!([])))
        } else {
            Err("not asked in this test".to_owned())
        }
    });
    let report = Report::new(assets_digest(&files), period(), reported);
    assert!(report.passed > 0 && report.not_run > 0);
    let text = report.to_json();

    let release = build_checked(
        "v1",
        &files,
        &Checks {
            report: Some(&text),
            required: false,
        },
    )
    .unwrap();
    assert_eq!(release.files["releases/v1/checks.json"], text);
    let counts = release.checks.unwrap();
    assert_eq!(
        (counts.passed, counts.failed, counts.not_run),
        (report.passed, report.failed, report.not_run)
    );
    // What the report does not call passed, a release that requires it does not either.
    assert!(!report.all_passed() && !counts.all_passed());
    assert!(matches!(
        build_checked(
            "v1",
            &files,
            &Checks {
                report: Some(&text),
                required: true
            }
        ),
        Err(ReleaseError::Checks(_))
    ));
}

/// A directory of its own for one test, removed when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn with_assets() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "ppcube-check-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for file in assets() {
            let target = path.join("claims/assets").join(&file.path);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(target, &file.text).unwrap();
        }
        Scratch(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tool(arguments: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_ppcube-check"))
        .args(arguments)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

// scenario: P1-CHK-005
#[test]
fn the_tool_plans_without_an_engine_and_reports_what_it_could_not_ask() {
    let scratch = Scratch::with_assets();
    let root = scratch.0.to_string_lossy().into_owned();
    let days = ["--from", "2026-01-01", "--to", "2026-06-30"];
    let base = ["--repository", root.as_str(), "--line", "claims"];

    let (code, out, _) = tool(&[&["plan"][..], &base, &days].concat());
    assert_eq!(code, 0);
    assert!(out.contains("grain:datasets/payment_rows\n  (payment_id) identifies one row of `payment_rows`\n  on warehouse: {"), "{out}");
    assert!(out.ends_with("19 checks\n"), "{out}");

    // No engine answers: every check is in the report as not run, and the
    // tool does not say that the assets passed.
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", listener.local_addr().unwrap())
    };
    let connections = scratch.0.join("connections.yaml");
    std::fs::write(&connections, format!("data_sources:\n  warehouse:\n    engine: presto\n    url: {closed}\n    user: checker\n")).unwrap();
    let report = scratch.0.join("report.json");
    let run = [
        "--connections",
        connections.to_str().unwrap(),
        "--report",
        report.to_str().unwrap(),
    ];
    let (code, out, error) = tool(&[&["run"][..], &base, &days, &run].concat());
    assert_eq!(code, 1, "{out}{error}");
    assert!(
        out.starts_with("0 passed, 0 failed, 19 not run; the report is in "),
        "{out}"
    );
    assert!(
        error.contains("not run  grain:datasets/payment_rows: the engine could not be reached"),
        "{error}"
    );
    let written: Value = serde_json::from_str(&std::fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!(written["not_run"], 19);
    assert_eq!(written["assets"], assets_digest(&assets()));

    // A data source the file does not have, and an engine that is not executed on.
    std::fs::write(&connections, "data_sources:\n  elsewhere:\n    engine: druid\n    url: http://127.0.0.1:1\n    user: u\n").unwrap();
    let (code, _, error) = tool(&[&["run"][..], &base, &days, &run].concat());
    assert_eq!(code, 1);
    assert!(
        error.contains("the connection file has no data source `warehouse`"),
        "{error}"
    );
    std::fs::write(&connections, "data_sources:\n  warehouse:\n    engine: doris\n    url: http://127.0.0.1:1\n    user: u\n").unwrap();
    let (code, _, error) = tool(&[&["run"][..], &base, &days, &run].concat());
    assert_eq!(code, 1);
    assert!(
        error.contains("statements are not executed on Doris yet"),
        "{error}"
    );

    // Assets with a fault are told with their file, and nothing is asked.
    std::fs::write(
        scratch.0.join("claims/assets/metrics/paid_losses.yaml"),
        "id: paid_losses\nversion: 1\n",
    )
    .unwrap();
    let (code, out, error) = tool(&[&["plan"][..], &base, &days].concat());
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(
        error.contains("metrics/paid_losses.yaml /: The key `name` is missing [required]"),
        "{error}"
    );

    for arguments in [
        vec![
            "plan",
            "--repository",
            &root,
            "--line",
            "claims",
            "--from",
            "2026-01-01",
        ],
        vec![
            "plan",
            "--repository",
            &root,
            "--line",
            "claims",
            "--from",
            "2026-02-01",
            "--to",
            "2026-01-01",
        ],
        vec![
            "plan",
            "--repository",
            &root,
            "--line",
            "claims",
            "--from",
            "2026-1-1",
            "--to",
            "2026-01-31",
        ],
        vec![
            "plan",
            "--repository",
            &root,
            "--line",
            "claims",
            "--from",
            "2026-01-01",
            "--to",
            "2026-01-31",
            "--report",
            "x",
        ],
        vec![
            "run",
            "--repository",
            &root,
            "--line",
            "claims",
            "--from",
            "2026-01-01",
            "--to",
            "2026-01-31",
        ],
        vec!["check", "--repository", &root],
        vec![],
    ] {
        let (code, out, error) = tool(&arguments);
        assert_eq!((code, out.as_str()), (2, ""), "{arguments:?}");
        assert!(error.contains("usage:"), "{arguments:?}");
    }
}

// scenario: P1-CHK-007
#[test]
fn a_one_to_many_join_is_checked_on_the_side_it_starts_from() {
    let files = changed(
        "datasets/claim_rows.yaml",
        "relationship: many_to_one",
        "relationship: one_to_many",
    );
    let plan = planned(&files);
    let keys: Vec<&str> = plan
        .checks
        .iter()
        .filter(|check| check.kind == CheckKind::JoinKey)
        .map(|check| check.id.as_str())
        .collect();
    // The side the join starts from, and not the dataset it joins.
    assert_eq!(keys, ["join_key:datasets/claim_rows->policy_rows:source"]);
    let check = plan
        .checks
        .iter()
        .find(|check| check.id == "join_key:datasets/claim_rows->policy_rows:source")
        .unwrap();
    assert_eq!(
        check.questions[0].query["dimensions"],
        json!(["claim_rows.policy_id"])
    );
    assert!(
        check.about.contains("identifies one row of `claim_rows`"),
        "{}",
        check.about
    );
    assert_eq!(check.period, None, "the whole of the side");
}
