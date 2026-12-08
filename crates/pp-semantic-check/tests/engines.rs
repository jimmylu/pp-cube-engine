//! The data checks on running engines.
//!
//! Not run by `cargo test`: the engines have to be there, with the insurance
//! fixture of the execution manifests loaded. Name their URLs and run the
//! ignored tests:
//!
//! ```sh
//! PPCUBE_PRESTO_URL=http://127.0.0.1:8080 PPCUBE_DRUID_URL=http://127.0.0.1:8888 \
//!   cargo test -p pp-semantic-check --test engines -- --ignored
//! ```

mod support;

use pp_semantic_check::{plan, run, CheckKind, Outcome, Report, Reported};
use pp_semantic_execute::Connections;
use pp_semantic_model::Period;
use pp_semantic_release::{assets_digest, catalogue, AssetFile};

fn period() -> Period {
    Period {
        from: "2026-01-01".to_owned(),
        to: "2026-06-30".to_owned(),
    }
}

fn connections(variable: &str, engine: &str, catalog: &str) -> Connections {
    let url = std::env::var(variable)
        .unwrap_or_else(|_| panic!("{variable} names the URL of the engine to test on"));
    let text = format!(
        "data_sources:\n  warehouse:\n    engine: {engine}\n    url: {url}\n    user: ppcube-test\n{catalog}"
    );
    Connections::parse(&text, &|_| None, &|_| Err(std::io::Error::other("none"))).unwrap()
}

fn checked(files: &[AssetFile], connections: &Connections) -> Vec<Reported> {
    let plan = plan(&catalogue(files).unwrap(), &period())
        .unwrap_or_else(|findings| panic!("{findings:#?}"));
    run(&plan, connections)
}

fn changed(mut files: Vec<AssetFile>, path: &str, from: &str, to: &str) -> Vec<AssetFile> {
    let file = files.iter_mut().find(|file| file.path == path).unwrap();
    assert!(file.text.contains(from), "{from} in {path}");
    file.text = file.text.replace(from, to);
    files
}

/// The assets pass every check, and each kind of fault in them is found by
/// the check that is for it.
fn checks_hold_and_find(files: Vec<AssetFile>, connections: &Connections, not_asked: &[&str]) {
    let reported = checked(&files, connections);
    let report = Report::new(assets_digest(&files), period(), reported);
    let not_passed: Vec<_> = report
        .checks
        .iter()
        .filter(|check| check.outcome != Outcome::Passed)
        .collect();
    // What the engine cannot be asked is not run, with the reason, and is
    // never taken as passed; everything else holds.
    assert_eq!(
        not_passed
            .iter()
            .map(|check| (check.id.as_str(), check.outcome))
            .collect::<Vec<_>>(),
        not_asked
            .iter()
            .map(|id| (*id, Outcome::NotRun))
            .collect::<Vec<_>>(),
        "{not_passed:#?}"
    );
    for check in &not_passed {
        assert!(
            check
                .detail
                .contains("another value where a filtered sum has none"),
            "{}",
            check.detail
        );
    }
    assert_eq!(report.all_passed(), not_asked.is_empty());
    assert_eq!(report.passed, 19 - not_asked.len());

    let found = |files: Vec<AssetFile>, kind: CheckKind| -> Reported {
        let reported = checked(&files, connections);
        let failed: Vec<&Reported> = reported
            .iter()
            .filter(|check| check.outcome == Outcome::Failed)
            .collect();
        failed
            .iter()
            .find(|check| check.kind == kind)
            .unwrap_or_else(|| panic!("no failed {kind:?} check in {reported:#?}"))
            .to_owned()
            .clone()
    };

    // A grain that does not identify a row: two payments of one claim.
    let repeated = changed(
        files.clone(),
        "datasets/payment_rows.yaml",
        "grain: [payment_id]",
        "grain: [claim_id]",
    );
    let grain = found(repeated, CheckKind::Grain);
    assert_eq!(grain.id, "grain:datasets/payment_rows");
    assert!(
        grain.detail.ends_with(") occurs 2 times"),
        "{}",
        grain.detail
    );

    // A join to a key that meets two rows: two claims of one policy.
    let multiplying = changed(
        files.clone(),
        "datasets/payment_rows.yaml",
        "on: [{ field: claim_id, to_field: claim_id }]",
        "on: [{ field: claim_id, to_field: policy_id }]",
    );
    let join = found(multiplying, CheckKind::JoinKey);
    assert_eq!(join.id, "join_key:datasets/payment_rows->claim_rows");
    assert_eq!(join.detail, "(4) occurs 2 times");

    // A baseline the implementation does not return.
    let off = changed(
        files.clone(),
        "baselines/severity_2026.yaml",
        "value: 1950",
        "value: 1900",
    );
    let baseline = found(off, CheckKind::Baseline);
    assert_eq!(
        baseline.id,
        "baseline:technical-metrics/m_indemnity_severity:3"
    );
    assert!(
        baseline.detail.starts_with("1950 where 1900 is expected"),
        "{}",
        baseline.detail
    );

    // An alternative that computes something else than its primary.
    let other = changed(
        files,
        "technical-metrics/m_paid_again.yaml",
        "input: paid\n",
        "input:\n  name: paid\n  filter:\n    - { member: payment_type, operator: equals, values: [INDEMNITY] }\ndeviation: Indemnity only.\n",
    );
    let primary = found(other, CheckKind::Primary);
    assert_eq!(primary.id, "primary:technical-metrics/m_paid_again");
    // February is expenses only: 400 for the primary, nothing for this one.
    assert!(
        primary
            .detail
            .contains("2026-02: no value where the primary has 400"),
        "{}",
        primary.detail
    );
}

// scenario: P1-CHK-006
#[test]
#[ignore = "needs a running Presto with the fixture loaded; see the top of this file"]
fn the_checks_hold_on_presto_and_find_each_fault() {
    let connections = connections("PPCUBE_PRESTO_URL", "presto", "    catalog: memory\n");
    checks_hold_and_find(support::assets(), &connections, &[]);
}

// scenario: P1-CHK-006
#[test]
#[ignore = "needs a running Druid with the fixture loaded; see the top of this file"]
fn the_checks_hold_on_druid_and_find_each_fault() {
    let connections = connections("PPCUBE_DRUID_URL", "druid", "");
    // As a deployment on Druid writes its datasets: the datasource in the
    // schema `druid`, and the time column that every datasource has.
    let files = support::assets()
        .into_iter()
        .map(|mut file| {
            file.text = file.text.replace("table: dw.", "table: druid.").replace(
                "- { name: paid_at, type: time, dimension: payment_date }",
                "- { name: paid_at, expr: \"{CUBE}.__time\", type: time, dimension: payment_date }",
            );
            file
        })
        .collect();
    // Druid drops the zero of a filtered sum; the kernel refuses the statement,
    // so that metric's dry run is not run and a release that requires the
    // checks is not made on Druid with it.
    checks_hold_and_find(
        files,
        &connections,
        &["dry_run:technical-metrics/m_paid_after_expenses"],
    );
}
