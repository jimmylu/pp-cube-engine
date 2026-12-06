//! Queries by business metric on the release of the example assets.

use std::path::Path;
use std::sync::Arc;

use pp_cube_compile::{compile, CompileContext, DialectId};
use pp_cube_model::{assemble, load_query, Model, ModelFile};
use pp_semantic_metric::{
    parse, plan, ColumnKind, MetricQuery, Outcome, Plan, Reason, Refusal, RefusalCode,
};
use pp_semantic_model::{Freshness, Role};
use pp_semantic_projection::Bindings;
use pp_semantic_release::{build, AssetFile, Release};
use serde_json::{json, Value};

/// The example assets of the meta-model, released.
fn release() -> Release {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../pp-semantic-model/tests/assets");
    let mut files = Vec::new();
    for kind in [
        "dimensions",
        "datasets",
        "views",
        "metrics",
        "baselines",
        "technical-metrics",
    ] {
        for entry in std::fs::read_dir(root.join(kind)).unwrap() {
            let entry = entry.unwrap().path();
            files.push(AssetFile {
                path: format!("{kind}/{}", entry.file_name().unwrap().to_string_lossy()),
                text: std::fs::read_to_string(&entry).unwrap(),
            });
        }
    }
    build("v1", &files).unwrap()
}

/// The binding file, read as the release wrote it.
fn bindings(release: &Release) -> Bindings {
    Bindings::read(&release.files["releases/v1/bindings.json"]).unwrap()
}

/// The Cube model of the release, as the compile service assembles it.
fn model(release: &Release) -> Arc<Model> {
    let files: Vec<ModelFile<'_>> = release
        .files
        .iter()
        .filter_map(|(path, text)| {
            Some(ModelFile {
                path: path.strip_prefix("models/v1/")?,
                text,
            })
        })
        .collect();
    Arc::new(assemble(&files).unwrap())
}

fn query(document: Value) -> MetricQuery {
    parse(&document.to_string()).unwrap_or_else(|refusal| panic!("{refusal}"))
}

fn planned(bindings: &Bindings, document: Value) -> Plan {
    plan(bindings, &query(document)).unwrap_or_else(|refusal| panic!("{refusal}"))
}

fn refused(bindings: &Bindings, document: Value) -> Refusal {
    plan(bindings, &query(document)).unwrap_err()
}

/// The outcome of each implementation, in the order they were tried.
fn outcomes(considered: &[pp_semantic_metric::Considered]) -> Vec<(&str, Outcome)> {
    considered
        .iter()
        .map(|one| (one.technical_metric.as_str(), one.outcome))
        .collect()
}

// scenario: P2-PLAN-001
#[test]
fn a_query_is_read_and_what_is_not_one_is_refused_with_its_place() {
    let read = query(json!({
        "metric": "paid_total",
        "dimensions": ["line_of_business", "region"],
        "time": { "from": "2026-01-01", "to": "2026-03-31", "granularity": "month" },
        "filters": [{ "dimension": "payment_type", "operator": "notEquals", "values": ["EXPENSE"] }],
        "needs": { "freshness": "intraday", "exactness": "exact" },
        "implementation": "tm_paid_total",
        "limit": 100,
        "timezone": "Europe/Berlin",
    }));
    assert_eq!(read.dimensions, ["line_of_business", "region"]);
    assert_eq!(read.needs.freshness, Some(Freshness::Intraday));
    // Written again, it is read as the same query.
    assert_eq!(query(serde_json::to_value(&read).unwrap()), read);
    // The least there is: a metric.
    let least = query(json!({ "metric": "paid_total" }));
    assert_eq!(
        serde_json::to_value(&least).unwrap(),
        json!({ "metric": "paid_total" })
    );

    for (document, at, what) in [
        (json!({ "metric": "Paid Total" }), "metric", "not an id"),
        (
            json!({ "metric": "paid_total", "dimensions": ["a", "b", "a"] }),
            "dimensions[2]",
            "asked twice",
        ),
        (
            json!({ "metric": "paid_total", "dimensions": ["a.b"] }),
            "dimensions[0]",
            "not an id",
        ),
        (
            json!({ "metric": "paid_total", "time": { "from": "2026-02-30", "to": "2026-03-01" } }),
            "time.from",
            "not a day",
        ),
        (
            json!({ "metric": "paid_total", "time": { "from": "2026-01-01", "to": "2026-1-31" } }),
            "time.to",
            "not a day",
        ),
        (
            json!({ "metric": "paid_total", "time": { "from": "2025-02-29", "to": "2025-03-01" } }),
            "time.from",
            "not a day",
        ),
        (
            json!({ "metric": "paid_total", "time": { "from": "2026-03-01", "to": "2026-02-01" } }),
            "time",
            "ends before it starts",
        ),
        (
            json!({ "metric": "paid_total", "filters": [{ "dimension": "region", "operator": "equals", "values": [] }] }),
            "filters[0].values",
            "needs a value",
        ),
        (
            json!({ "metric": "paid_total", "filters": [{ "dimension": "Region", "operator": "equals", "values": ["N"] }] }),
            "filters[0].dimension",
            "not an id",
        ),
        (
            json!({ "metric": "paid_total", "implementation": "" }),
            "implementation",
            "not an id",
        ),
        (
            json!({ "metric": "paid_total", "limit": 0 }),
            "limit",
            "between 1 and",
        ),
        (
            json!({ "metric": "paid_total", "limit": 50001 }),
            "limit",
            "between 1 and",
        ),
        (
            json!({ "metric": "paid_total", "timezone": "" }),
            "timezone",
            "empty",
        ),
    ] {
        let refusal = parse(&document.to_string()).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::InvalidQuery, "{document}");
        assert_eq!(refusal.at.as_deref(), Some(at), "{document}");
        assert!(
            refusal.message.contains(what),
            "{document}: {}",
            refusal.message
        );
    }
    // A leap day is a day.
    query(json!({ "metric": "paid_total", "time": { "from": "2024-02-29", "to": "2024-02-29" } }));

    // What is not the structure: no place, and what is wrong with it.
    for (text, what) in [
        ("{", "not a JSON document"),
        ("[]", "not an object with keys"),
        (
            r#"["paid_total",[],null,[],{},null,null,null]"#,
            "not an object with keys",
        ),
        (r#"{"dimensions":[]}"#, "missing field `metric`"),
        (
            r#"{"metric":"paid_total","measures":["x"]}"#,
            "unknown field `measures`",
        ),
        (
            r#"{"metric":"paid_total","time":{"from":"2026-01-01","to":"2026-01-31","granularity":"hour"}}"#,
            "unknown variant `hour`",
        ),
        (
            r#"{"metric":"paid_total","filters":[{"dimension":"region","operator":"contains","values":["N"]}]}"#,
            "unknown variant `contains`",
        ),
        (
            r#"{"metric":"paid_total","needs":{"freshness":"weekly"}}"#,
            "unknown variant `weekly`",
        ),
        (
            r#"{"metric":"paid_total","filters":[{"dimension":"region","operator":"equals","values":[1]}]}"#,
            "invalid type",
        ),
    ] {
        let refusal = parse(text).unwrap_err();
        assert_eq!(
            (refusal.code, refusal.at.as_deref()),
            (RefusalCode::InvalidQuery, None),
            "{text}"
        );
        assert!(
            refusal.message.contains(what),
            "{text}: {}",
            refusal.message
        );
    }
    // A structure inside is written with its keys too.
    for (text, at) in [
        (
            r#"{"metric":"paid_total","time":["2026-01-01","2026-01-31",null]}"#,
            "time",
        ),
        (r#"{"metric":"paid_total","needs":[null,null]}"#, "needs"),
        (
            r#"{"metric":"paid_total","filters":[["region","equals",["N"]]]}"#,
            "filters[0]",
        ),
    ] {
        let refusal = parse(text).unwrap_err();
        assert_eq!(refusal.at.as_deref(), Some(at), "{text}");
        assert!(
            refusal.message.contains("not an object with keys"),
            "{text}"
        );
    }
    // A query made in a program is checked like one that was read.
    let mut made = least.clone();
    made.limit = Some(0);
    let release = release();
    assert_eq!(
        plan(&bindings(&release), &made).unwrap_err().code,
        RefusalCode::InvalidQuery
    );
}

// scenario: P2-PLAN-002
#[test]
fn a_plan_names_the_implementation_and_writes_a_cube_query_the_kernel_compiles() {
    let release = release();
    let bindings = bindings(&release);
    let model = model(&release);

    let plan = planned(
        &bindings,
        json!({
            "metric": "paid_total",
            "dimensions": ["line_of_business", "region"],
            "time": { "from": "2026-01-01", "to": "2026-03-31", "granularity": "month" },
            "filters": [{ "dimension": "payment_type", "operator": "notEquals", "values": ["EXPENSE"] }],
            "limit": 100,
        }),
    );
    assert_eq!(
        (
            plan.metric.as_str(),
            plan.metric_version,
            plan.name.as_str()
        ),
        ("paid_total", 1, "Paid")
    );
    assert_eq!(plan.implementation.technical_metric, "tm_paid_total");
    assert_eq!(plan.implementation.role, Role::Primary);
    assert_eq!(plan.timezone, "UTC");
    // The caller wrote dimensions; the Cube query has the members of the view.
    assert_eq!(
        plan.query,
        json!({
            "measures": ["claims_overview.tm_paid_total"],
            "dimensions": ["claims_overview.line_of_business", "claims_overview.region_cd"],
            "timeDimensions": [{
                "dimension": "claims_overview.paid_at",
                "dateRange": ["2026-01-01", "2026-03-31"],
                "granularity": "month",
            }],
            "filters": [{
                "member": "claims_overview.payment_type",
                "operator": "notEquals",
                "values": ["EXPENSE"],
            }],
            "order": [
                ["claims_overview.paid_at", "asc"],
                ["claims_overview.line_of_business", "asc"],
                ["claims_overview.region_cd", "asc"],
            ],
            "limit": 100,
        })
    );
    // And what each member is to the caller, in the order asked.
    let columns: Vec<(&str, ColumnKind, &str)> = plan
        .columns
        .iter()
        .map(|column| (column.member.as_str(), column.kind, column.id.as_str()))
        .collect();
    assert_eq!(
        columns,
        [
            (
                "claims_overview.line_of_business",
                ColumnKind::Dimension,
                "line_of_business"
            ),
            ("claims_overview.region_cd", ColumnKind::Dimension, "region"),
            (
                "claims_overview.paid_at",
                ColumnKind::Time,
                "accounting_date"
            ),
            (
                "claims_overview.tm_paid_total",
                ColumnKind::Metric,
                "paid_total"
            ),
        ]
    );

    // The least query: the metric alone, of all time.
    let alone = planned(
        &bindings,
        json!({ "metric": "paid_total", "timezone": "Europe/Berlin" }),
    );
    assert_eq!(
        alone.query,
        json!({ "measures": ["claims_overview.tm_paid_total"] })
    );
    assert_eq!(alone.timezone, "Europe/Berlin");
    assert_eq!(alone.columns.len(), 1);
    // A period without a granularity is one value, and no column of time.
    let whole = planned(
        &bindings,
        json!({ "metric": "paid_total", "time": { "from": "2026-01-01", "to": "2026-12-31" } }),
    );
    assert_eq!(
        whole.query["timeDimensions"],
        json!([{ "dimension": "claims_overview.paid_at", "dateRange": ["2026-01-01", "2026-12-31"] }])
    );
    assert!(whole
        .columns
        .iter()
        .all(|column| column.kind != ColumnKind::Time));
    // One value has no order to give.
    assert!(whole.query.get("order").is_none() && alone.query.get("order").is_none());

    // The kernel compiles what was planned, on the model of the same release,
    // for each engine, and asks for exactly the planned members.
    for plan in [&plan, &alone, &whole] {
        let cube = load_query(&plan.query.to_string()).unwrap();
        for dialect in [DialectId::Presto, DialectId::Doris, DialectId::Druid] {
            let context = CompileContext {
                request_id: String::new(),
                dialect,
                timezone: plan.timezone.clone(),
                security_filters: Vec::new(),
            };
            let compiled = compile(&model, &cube, &context)
                .unwrap_or_else(|error| panic!("{dialect:?} {}: {error}", plan.query));
            assert_eq!(compiled.columns.len(), plan.columns.len(), "{dialect:?}");
        }
    }

    // The same query on the same release is the same plan.
    insta::assert_snapshot!(
        "plan",
        format!("{:#}", serde_json::to_value(&plan).unwrap())
    );
}

// scenario: P2-PLAN-003
#[test]
fn the_first_implementation_that_fits_answers_and_each_says_why() {
    let release = release();
    let bindings = bindings(&release);
    let fast = |more: Value| {
        let mut document = json!({
            "metric": "paid_total",
            "time": { "from": "2026-01-01", "to": "2026-06-30" },
            "filters": [{ "dimension": "line_of_business", "operator": "equals", "values": ["MOTOR"] }],
        });
        for (key, value) in more.as_object().unwrap() {
            document[key] = value.clone();
        }
        document
    };

    // Both fit: the larger priority answers, and the other is said to fit.
    let plan = planned(&bindings, fast(json!({})));
    assert_eq!(
        outcomes(&plan.considered),
        [
            ("tm_paid_total", Outcome::Chosen),
            ("tm_paid_total_fast", Outcome::Fits)
        ]
    );
    // Fresher data is needed: the primary is daily, the alternative answers.
    let plan = planned(
        &bindings,
        fast(json!({ "needs": { "freshness": "realtime" } })),
    );
    assert_eq!(plan.implementation.technical_metric, "tm_paid_total_fast");
    assert_eq!(
        plan.query["measures"],
        json!(["claims_overview.tm_paid_total_fast"])
    );
    assert_eq!(
        plan.considered[0].reasons,
        [Reason::NotFreshEnough {
            freshness: Freshness::Daily
        }]
    );
    assert_eq!(plan.considered[1].outcome, Outcome::Chosen);
    // Daily is met by anything; intraday by realtime.
    for (needed, chosen) in [
        ("daily", "tm_paid_total"),
        ("intraday", "tm_paid_total_fast"),
    ] {
        let plan = planned(&bindings, fast(json!({ "needs": { "freshness": needed } })));
        assert_eq!(plan.implementation.technical_metric, chosen, "{needed}");
    }
    // Named, the alternative answers though the primary would.
    let plan = planned(
        &bindings,
        fast(json!({ "implementation": "tm_paid_total_fast" })),
    );
    assert_eq!(
        outcomes(&plan.considered),
        [
            ("tm_paid_total", Outcome::DoesNotFit),
            ("tm_paid_total_fast", Outcome::Chosen)
        ]
    );
    assert_eq!(plan.considered[0].reasons, [Reason::NotRequested]);

    // Where the alternative does not reach, nothing answers a need for
    // fresh data, and the refusal says why of each implementation.
    let scope = Reason::ScopeNotCovered {
        dimension: "line_of_business".to_owned(),
        values: vec!["MOTOR".to_owned(), "PROPERTY".to_owned()],
    };
    let covered = Reason::PeriodNotCovered {
        from: Some("2025-01-01".to_owned()),
        to: Some("2026-12-31".to_owned()),
    };
    let stale = Reason::NotFreshEnough {
        freshness: Freshness::Daily,
    };
    let realtime = json!({ "freshness": "realtime" });
    for (document, reasons) in [
        // No filter on the dimension of its scope.
        (
            json!({ "metric": "paid_total", "needs": realtime, "time": { "from": "2026-01-01", "to": "2026-06-30" } }),
            vec![scope.clone()],
        ),
        // A value outside its scope.
        (
            fast(
                json!({ "needs": realtime, "filters": [{ "dimension": "line_of_business", "operator": "equals", "values": ["MOTOR", "LIABILITY"] }] }),
            ),
            vec![scope.clone()],
        ),
        // Held away from a value is not held to the scope.
        (
            fast(
                json!({ "needs": realtime, "filters": [{ "dimension": "line_of_business", "operator": "notEquals", "values": ["LIABILITY"] }] }),
            ),
            vec![scope.clone()],
        ),
        // A period that begins before it does, or ends after.
        (
            fast(
                json!({ "needs": realtime, "time": { "from": "2024-12-31", "to": "2025-06-30" } }),
            ),
            vec![covered.clone()],
        ),
        (
            fast(
                json!({ "needs": realtime, "time": { "from": "2026-12-01", "to": "2027-01-01" } }),
            ),
            vec![covered.clone()],
        ),
        // No period at all: it covers part of time only.
        (
            json!({ "metric": "paid_total", "needs": realtime, "filters": [{ "dimension": "line_of_business", "operator": "equals", "values": ["MOTOR"] }] }),
            vec![Reason::CoverageNeedsPeriod],
        ),
        // An exact value, fresh: the alternative is approximate.
        (
            fast(json!({ "needs": { "freshness": "realtime", "exactness": "exact" } })),
            vec![Reason::NotExact],
        ),
    ] {
        let refusal = refused(&bindings, document.clone());
        assert_eq!(refusal.code, RefusalCode::NoImplementation, "{document}");
        assert_eq!(
            outcomes(&refusal.considered),
            [
                ("tm_paid_total", Outcome::DoesNotFit),
                ("tm_paid_total_fast", Outcome::DoesNotFit)
            ]
        );
        assert_eq!(
            refusal.considered[0].reasons,
            std::slice::from_ref(&stale),
            "{document}"
        );
        assert_eq!(refusal.considered[1].reasons, reasons, "{document}");
    }
    // The edges of the coverage are covered, and so is a second filter
    // that narrows further.
    planned(
        &bindings,
        fast(json!({ "needs": realtime, "time": { "from": "2025-01-01", "to": "2026-12-31" } })),
    );
    planned(
        &bindings,
        fast(json!({ "needs": realtime, "filters": [
        { "dimension": "line_of_business", "operator": "notEquals", "values": ["LIABILITY"] },
        { "dimension": "line_of_business", "operator": "equals", "values": ["PROPERTY", "MOTOR"] },
    ] })),
    );
    // As text, a refusal lists them.
    let text = refused(
        &bindings,
        fast(json!({ "needs": { "freshness": "realtime", "exactness": "exact" } })),
    )
    .to_string();
    assert_eq!(
        text,
        "No implementation of `paid_total` can answer the query\n  tm_paid_total: its data is daily\n  tm_paid_total_fast: it is approximate"
    );

    // A metric counted over time needs a period.
    let refusal = refused(&bindings, json!({ "metric": "paid_year_to_date" }));
    assert_eq!(refusal.considered[0].reasons, [Reason::PeriodRequired]);
    planned(
        &bindings,
        json!({ "metric": "paid_year_to_date", "time": { "from": "2026-01-01", "to": "2026-03-31", "granularity": "month" } }),
    );
    // A deprecated implementation serves nothing, named or not.
    for document in [
        json!({ "metric": "paid_trailing_year", "time": { "from": "2026-01-01", "to": "2026-03-31" } }),
        json!({ "metric": "paid_trailing_year", "implementation": "tm_paid_trailing_year", "time": { "from": "2026-01-01", "to": "2026-03-31" } }),
    ] {
        let refusal = refused(&bindings, document);
        assert_eq!(refusal.code, RefusalCode::NoImplementation);
        assert_eq!(refusal.considered[0].reasons, [Reason::Deprecated]);
    }
    // Every reason an implementation has is given, not the first.
    let refusal = refused(
        &bindings,
        json!({ "metric": "paid_total", "implementation": "tm_paid_total_fast", "needs": { "exactness": "exact" } }),
    );
    assert_eq!(
        refusal.considered[1].reasons,
        [Reason::CoverageNeedsPeriod, scope, Reason::NotExact]
    );
}

// scenario: P2-PLAN-004
#[test]
fn what_the_release_does_not_have_is_refused_before_any_implementation_is_tried() {
    let release = release();
    let bindings = bindings(&release);
    for (document, code, at) in [
        (
            json!({ "metric": "no_such_metric" }),
            RefusalCode::UnknownMetric,
            "metric",
        ),
        (
            json!({ "metric": "paid_total", "dimensions": ["region", "no_such"] }),
            RefusalCode::UnknownDimension,
            "dimensions[1]",
        ),
        (
            json!({ "metric": "paid_total", "filters": [{ "dimension": "no_such", "operator": "equals", "values": ["x"] }] }),
            RefusalCode::UnknownDimension,
            "filters[0].dimension",
        ),
        // Time is asked by a period and a granularity, never as a grouping.
        (
            json!({ "metric": "paid_total", "dimensions": ["accounting_date"] }),
            RefusalCode::TimeDimension,
            "dimensions[0]",
        ),
        (
            json!({ "metric": "paid_total", "filters": [{ "dimension": "report_date", "operator": "equals", "values": ["2026-01-01"] }] }),
            RefusalCode::TimeDimension,
            "filters[0].dimension",
        ),
        (
            json!({ "metric": "paid_total", "implementation": "tm_paid_per_claim" }),
            RefusalCode::UnknownImplementation,
            "implementation",
        ),
    ] {
        let refusal = refused(&bindings, document.clone());
        assert_eq!(
            (refusal.code, refusal.at.as_deref()),
            (code, Some(at)),
            "{document}"
        );
        assert!(refusal.considered.is_empty(), "{document}");
    }
    // As a document, a refusal is its code, its place and its words.
    let refusal = refused(&bindings, json!({ "metric": "no_such_metric" }));
    assert_eq!(
        serde_json::to_value(&refusal).unwrap(),
        json!({
            "code": "unknown_metric",
            "at": "metric",
            "message": "The release has no business metric `no_such_metric`",
        })
    );
    let refusal = refused(&bindings, json!({ "metric": "paid_year_to_date" }));
    assert_eq!(
        serde_json::to_value(&refusal).unwrap()["considered"],
        json!([{
            "technical_metric": "tm_paid_year_to_date",
            "version": 1,
            "role": "primary",
            "priority": 0,
            "outcome": "does_not_fit",
            "reasons": [{ "code": "period_required" }],
        }])
    );
}

// scenario: P2-PLAN-005
#[test]
fn the_binding_file_of_a_release_is_read_back() {
    let release = release();
    let text = &release.files["releases/v1/bindings.json"];
    let read = Bindings::read(text).unwrap();
    // Nothing is lost: written again it is the file.
    assert_eq!(
        format!("{}\n", serde_json::to_string_pretty(&read).unwrap()),
        *text
    );
    // Every dimension an implementation can be asked by is described.
    for implementation in read
        .metrics
        .values()
        .flat_map(|metric| &metric.implementations)
    {
        for dimension in implementation.dimensions.keys() {
            assert!(read.dimensions.contains_key(dimension), "{dimension}");
        }
    }
    assert_eq!(read.dimensions["region"].name, "Region");

    let mut other: Value = serde_json::from_str(text).unwrap();
    other["schema"] = 2.into();
    assert!(Bindings::read(&other.to_string())
        .unwrap_err()
        .contains("schema 2"));
    assert!(Bindings::read("{").unwrap_err().contains("cannot be read"));
}
