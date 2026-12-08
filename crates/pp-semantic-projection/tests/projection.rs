//! Projection through its public interface, with the kernel compiling what
//! it produces.

use std::path::Path;
use std::sync::Arc;

use pp_cube_compile::{compile, CompileContext, CompileError, Compiled, DialectId};
use pp_cube_model::{load_query, load_yaml, validate_model, Model};
use pp_semantic_model::{load_value, AssetKind, Catalogue, Finding};
use pp_semantic_projection::{project, to_yaml, Projection};
use serde_json::{json, Value};

const DIALECTS: [DialectId; 3] = [DialectId::Presto, DialectId::Doris, DialectId::Druid];
const DATASET: AssetKind = AssetKind::Dataset;
const TECHNICAL: AssetKind = AssetKind::TechnicalMetric;

/// The example documents of the meta-model: kind, id, document.
fn documents() -> Vec<(AssetKind, String, Value)> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../pp-semantic-model/tests/assets");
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

/// A change to the document of one example.
type Change<'a> = (AssetKind, &'a str, &'a dyn Fn(&mut Value));

fn changed(changes: &[Change<'_>]) -> Vec<(AssetKind, String, Value)> {
    let mut documents = documents();
    for (kind, id, change) in changes {
        let document = documents
            .iter_mut()
            .find(|(of, name, _)| of == kind && name == id)
            .unwrap_or_else(|| panic!("no example {id}"));
        change(&mut document.2);
    }
    documents
}

fn projected(changes: &[Change<'_>]) -> Projection {
    project(&catalogue_of(&changed(changes)))
        .unwrap_or_else(|findings| panic!("not projected: {findings:#?}"))
}

fn refused(changes: &[Change<'_>]) -> Vec<Finding> {
    project(&catalogue_of(&changed(changes))).expect_err("projected")
}

#[track_caller]
fn assert_refused(findings: &[Finding], id: &str, path: &str, rule: &str) {
    assert!(
        findings.iter().any(|finding| finding.id == id
            && finding.issue.path == path
            && finding.issue.rule == rule),
        "no `{rule}` at `{id}{path}` in {findings:#?}"
    );
}

/// The metric by month and line of business, for the first quarter.
fn by_month(member: &str) -> String {
    json!({
        "measures": [format!("claims_overview.{member}")],
        "dimensions": ["claims_overview.line_of_business"],
        "timeDimensions": [{
            "dimension": "claims_overview.paid_at",
            "granularity": "month",
            "dateRange": ["2026-01-01", "2026-03-31"],
        }],
    })
    .to_string()
}

fn compiled(model: &Arc<Model>, query: &str, dialect: DialectId) -> Result<Compiled, CompileError> {
    let context = CompileContext {
        request_id: String::new(),
        dialect,
        timezone: "UTC".into(),
        security_filters: Vec::new(),
    };
    compile(model, &load_query(query).unwrap(), &context)
}

fn sql(model: &Arc<Model>, member: &str, dialect: DialectId) -> String {
    compiled(model, &by_month(member), dialect)
        .unwrap_or_else(|error| panic!("{member} on {dialect:?}: {error:?}"))
        .sql
}

/// The examples Druid is not given: each takes a filtered sum as zero where it
/// has no value, and Druid 26 drops that zero, so the kernel refuses by name.
const REFUSED_ON_DRUID: [&str; 2] = ["tm_expenses_per_claim", "tm_paid_net_of_expenses"];

/// Whether the kernel refuses `member` for `dialect`, as it has to for those
/// examples on Druid and for nothing else.
fn refused_there(model: &Arc<Model>, member: &str, dialect: DialectId) -> bool {
    let refused = dialect == DialectId::Druid && REFUSED_ON_DRUID.contains(&member);
    if refused {
        match compiled(model, &by_month(member), dialect) {
            Err(CompileError::Unsupported(reason)) => assert!(
                reason.starts_with("The query gives another value where a filtered sum has none"),
                "{member}: {reason}"
            ),
            other => panic!("{member} on Druid: expected a refusal by name, got {other:?}"),
        }
    }
    refused
}

fn technical_metrics() -> Vec<String> {
    documents()
        .into_iter()
        .filter(|(kind, _, _)| *kind == TECHNICAL)
        .map(|(_, id, _)| id)
        .collect()
}

// scenario: P1-PROJ-001
#[test]
fn the_examples_project_to_a_cube_model_the_kernel_accepts() {
    let projection = projected(&[]);
    let model = &projection.model;
    assert_eq!(validate_model(model), [], "the kernel's own validation");

    // A dataset is a cube nobody asks directly; a view is what is asked.
    let cubes: Vec<_> = model.cubes.iter().map(|cube| cube.name.as_str()).collect();
    assert_eq!(
        cubes,
        [
            "claim_payments",
            "claim_reserves",
            "claims",
            "policies",
            "products"
        ]
    );
    assert!(model.cubes.iter().all(|cube| cube.public == Some(false)));
    assert_eq!(model.views.len(), 1);
    assert_eq!(model.views[0].name, "claims_overview");

    insta::assert_snapshot!("projected_model", to_yaml(model));
}

// scenario: P1-PROJ-011
#[test]
fn the_model_as_text_has_no_empty_key_and_loads_back_the_same() {
    let model = projected(&[]).model;
    let text = to_yaml(&model);
    assert!(!text.contains("null") && !text.contains("[]"), "{text}");
    assert_eq!(load_yaml(&text).unwrap(), model);
    // Keys are in the order a person writes them, not sorted.
    let cube = text
        .lines()
        .skip_while(|line| *line != "- name: claim_payments")
        .take(4);
    assert_eq!(
        cube.collect::<Vec<_>>(),
        [
            "- name: claim_payments",
            "  sql: SELECT * FROM dw.ins_claim_payment WHERE is_reversed = FALSE AND paid_at IS NOT NULL",
            "  data_source: warehouse",
            "  description: One row a payment made on a claim.",
        ]
    );
}

// scenario: P1-PROJ-002
#[test]
fn every_technical_metric_is_one_member_the_kernel_compiles_for_the_three_engines() {
    let model = Arc::new(projected(&[]).model);
    let view = model.expanded();
    let view = view
        .cubes
        .iter()
        .find(|cube| cube.name == "claims_overview")
        .unwrap();
    let mut presto = String::new();
    for metric in technical_metrics() {
        assert!(
            view.measures.iter().any(|measure| measure.name == metric),
            "`{metric}` is a member of the view"
        );
        for dialect in DIALECTS {
            if refused_there(&model, &metric, dialect) {
                continue;
            }
            let statement = sql(&model, &metric, dialect);
            if dialect == DialectId::Presto {
                presto.push_str(&format!("-- {metric}\n{statement}\n\n"));
            }
        }
    }
    insta::assert_snapshot!("technical_metrics_presto", presto);
}

// scenario: P1-PROJ-003
#[test]
fn logic_stated_on_the_input_or_carried_by_the_measure_is_the_same_sql() {
    let mut documents = documents();
    // The same metric written on the measure that carries the filter itself.
    let mut other = documents
        .iter()
        .find(|(_, id, _)| id == "tm_indemnity_severity")
        .unwrap()
        .clone();
    other.2["id"] = json!("tm_other");
    other.2["numerator"] = json!("indemnity_paid");
    other.2["profile"]["role"] = json!("alternative");
    // A second implementation needs a reason in its profile.
    other.2["profile"]["freshness"] = json!("intraday");
    other.2["priority"] = json!(1);
    documents.push(other);
    let model = Arc::new(project(&catalogue_of(&documents)).unwrap().model);
    for dialect in DIALECTS {
        let stated = sql(&model, "tm_indemnity_severity", dialect);
        let carried = sql(&model, "tm_other", dialect);
        assert!(stated.contains("'INDEMNITY'"), "{stated}");
        assert_eq!(
            stated.replace("tm_indemnity_severity", "tm_other"),
            carried,
            "{dialect:?}"
        );
    }
}

// scenario: P1-PROJ-004
#[test]
fn a_mandatory_filter_is_in_every_statement_that_reads_the_dataset() {
    let model = Arc::new(projected(&[]).model);
    let cube = model
        .cubes
        .iter()
        .find(|cube| cube.name == "claim_payments")
        .unwrap();
    assert_eq!(cube.sql_table, None);
    assert_eq!(
        cube.sql.as_deref(),
        Some(
            "SELECT * FROM dw.ins_claim_payment WHERE is_reversed = FALSE AND paid_at IS NOT NULL"
        )
    );
    // A dataset without one is read as its table.
    let claims = model
        .cubes
        .iter()
        .find(|cube| cube.name == "claims")
        .unwrap();
    assert_eq!(
        (claims.sql_table.as_deref(), claims.sql.as_deref()),
        (Some("dw.ins_claim"), None)
    );

    for metric in technical_metrics() {
        for dialect in DIALECTS {
            if refused_there(&model, &metric, dialect) {
                continue;
            }
            let statement = sql(&model, &metric, dialect);
            assert!(
                statement.contains("WHERE is_reversed = FALSE AND paid_at IS NOT NULL)"),
                "{metric} on {dialect:?}: {statement}"
            );
            assert!(
                !statement.contains("FROM  dw.ins_claim_payment"),
                "{metric}: read without it"
            );
        }
    }
    // Asked by the cube's own member, as a caller of the compile service
    // could, the answer is the same or there is none.
    let direct = json!({ "measures": ["claim_payments.paid_total"] }).to_string();
    if let Ok(direct) = compiled(&model, &direct, DialectId::Presto) {
        assert!(
            direct
                .sql
                .contains("WHERE is_reversed = FALSE AND paid_at IS NOT NULL)"),
            "{}",
            direct.sql
        );
    }
}

// scenario: P1-PROJ-005
#[test]
fn a_filter_on_an_input_narrows_that_input_only() {
    // A field of another dataset, which the measure's dataset reaches, and a
    // value with a quote in it.
    let model = Arc::new(
        projected(&[(TECHNICAL, "tm_expense_share", &|d| {
            d["inputs"][0]["filter"] = json!([
                { "member": "payment_type", "operator": "equals", "values": ["EXPENSE"] },
                { "member": "cause_cd", "operator": "notEquals", "values": ["ACT'S"] },
                { "member": "line_of_business", "operator": "equals", "values": ["MOTOR", "PROPERTY"] },
            ]);
        })])
        .model,
    );
    for dialect in DIALECTS {
        let statement = sql(&model, "tm_expense_share", dialect);
        let conditions = [
            ".payment_type = 'EXPENSE'",
            ".cause_cd <> 'ACT''S'",
            ".cause_cd IS NULL",
            ".line_of_business IN ('MOTOR', 'PROPERTY')",
        ];
        for condition in conditions {
            assert_eq!(
                statement.matches(condition).count(),
                1,
                "{dialect:?} {condition}: {statement}"
            );
        }
        // The other input, the same measure, is summed without them.
        assert!(statement.matches("paid_amount").count() >= 2, "{statement}");
    }
    // Asked without any dimension, the datasets the conditions are on are
    // still joined: the filter brings its own joins.
    let alone = json!({ "measures": ["claims_overview.tm_expense_share"] }).to_string();
    for dialect in DIALECTS {
        let statement = compiled(&model, &alone, dialect).unwrap().sql;
        for table in ["dw.ins_claim ", "dw.ins_product "] {
            assert!(
                statement.contains(table),
                "{dialect:?} joins {table}: {statement}"
            );
        }
        assert!(
            statement.contains(".line_of_business IN ('MOTOR', 'PROPERTY')"),
            "{statement}"
        );
    }
    insta::assert_snapshot!(
        "filter_across_datasets_presto",
        sql(&model, "tm_expense_share", DialectId::Presto)
    );
}

// scenario: P1-PROJ-006
#[test]
fn helper_measures_are_generated_and_not_offered() {
    let projection = projected(&[]);
    let model = Arc::new(projection.model);
    let payments = model
        .cubes
        .iter()
        .find(|cube| cube.name == "claim_payments")
        .unwrap();
    let names: Vec<_> = payments
        .measures
        .iter()
        .map(|measure| measure.name.as_str())
        .collect();
    for helper in [
        "tm_indemnity_severity__numerator_filtered",
        "tm_paid_growth_annual__paid_prior_shifted",
        "tm_expenses_prior_year__filtered",
        "tm_expense_share__expenses_filtered",
        "tm_indemnity_severity_prior_year__indemnity_filtered",
        "tm_indemnity_severity_prior_year__indemnity_shifted",
        "tm_indemnity_severity_prior_year__claims_shifted",
    ] {
        assert!(names.contains(&helper), "{helper} in {names:?}");
        let asked = compiled(&model, &by_month(helper), DialectId::Presto);
        assert!(asked.is_err(), "`{helper}` is not a member of the view");
    }
    // A filter on a measure of another dataset is generated beside that measure.
    let claims = model
        .cubes
        .iter()
        .find(|cube| cube.name == "claims")
        .unwrap();
    assert!(claims
        .measures
        .iter()
        .any(|measure| measure.name == "tm_indemnity_severity_prior_year__claims_filtered"));

    // The measure of a metric leads back to its definition.
    let severity = payments
        .measures
        .iter()
        .find(|m| m.name == "tm_indemnity_severity")
        .unwrap();
    assert_eq!(
        severity.meta,
        Some(json!({
            "technical_metric": "tm_indemnity_severity",
            "business_metric": "indemnity_severity",
            "version": 2,
        }))
    );
    assert_eq!(
        severity.title.as_deref(),
        Some("Indemnity severity, from payments")
    );
    assert_eq!(
        severity.sql.as_deref(),
        Some("{tm_indemnity_severity__numerator_filtered} / NULLIF({claims.claim_count}, 0)")
    );
    let growth = payments
        .measures
        .iter()
        .find(|m| m.name == "tm_paid_growth_annual")
        .unwrap();
    assert_eq!(
        growth.sql.as_deref(),
        Some("((({paid_total} - {tm_paid_growth_annual__paid_prior_shifted}) / NULLIF({tm_paid_growth_annual__paid_prior_shifted}, 0)) * 100)")
    );
    assert_eq!(growth.multi_stage, Some(true));
    // Built on another technical metric: a reference to its measure.
    let per_claim = payments
        .measures
        .iter()
        .find(|m| m.name == "tm_paid_per_claim")
        .unwrap();
    assert_eq!(
        per_claim.sql.as_deref(),
        Some("({tm_paid_total} / NULLIF({claims.claim_count}, 0))")
    );
}

// scenario: P1-PROJ-007
#[test]
fn the_binding_file_says_where_each_implementation_is_found() {
    let projection = projected(&[]);
    let bindings = &projection.bindings;
    assert_eq!(bindings.schema, 1);
    let ids: Vec<_> = documents()
        .into_iter()
        .filter(|(kind, _, _)| *kind == AssetKind::BusinessMetric)
        .map(|(_, id, _)| id)
        .collect();
    assert_eq!(bindings.metrics.keys().cloned().collect::<Vec<_>>(), ids);

    let paid = &bindings.metrics["paid_total"];
    let order: Vec<_> = paid
        .implementations
        .iter()
        .map(|implementation| {
            (
                implementation.technical_metric.as_str(),
                implementation.priority,
            )
        })
        .collect();
    assert_eq!(
        order,
        [("tm_paid_total", 0), ("tm_paid_total_fast", -5)],
        "larger priority first"
    );
    let fast = &paid.implementations[1];
    assert_eq!(fast.member, "claims_overview.tm_paid_total_fast");
    assert_eq!(fast.time, "claims_overview.paid_at");
    assert_eq!(fast.data_source, "warehouse");
    assert_eq!(fast.tolerance, Some(0.01));
    assert_eq!(fast.scope["line_of_business"], ["MOTOR", "PROPERTY"]);
    assert_eq!(
        fast.dimensions["line_of_business"],
        "claims_overview.line_of_business"
    );
    assert_eq!(
        fast.dimensions["report_date"],
        "claims_overview.reported_at"
    );
    assert!(
        !fast
            .dimensions
            .values()
            .any(|member| member.ends_with(".cause_cd")),
        "it stands for none"
    );

    // What each computes, and in what the second differs from the primary.
    let severity = &bindings.metrics["indemnity_severity"].implementations;
    assert_eq!(severity.len(), 2);
    assert_eq!(
        severity[0].definition,
        "sum(claim_payments.paid_amount)[payment_type equals INDEMNITY] / count(claims) by accounting_date"
    );
    assert!(severity[0].differences.is_empty() && severity[0].deviation.is_none());
    assert_eq!(
        severity[1].technical_metric,
        "tm_indemnity_severity_known_cause"
    );
    assert_eq!(
        severity[1].differences,
        ["filter: `claims.cause_cd set on count(claims)` where the primary has `none`"]
    );
    assert_eq!(
        severity[1].deviation.as_deref(),
        Some("Counts only the claims that have a recorded cause.")
    );
    assert!(bindings
        .metrics
        .values()
        .flat_map(|binding| &binding.implementations)
        .all(|implementation| implementation.definition.contains(" by ")));

    // What is shifted or accumulated needs a period to be asked with.
    let over_time: Vec<_> = bindings
        .metrics
        .values()
        .flat_map(|binding| &binding.implementations)
        .filter(|implementation| implementation.time_required)
        .map(|implementation| implementation.technical_metric.as_str())
        .collect();
    assert_eq!(
        over_time,
        [
            "tm_expenses_prior_year",
            "tm_indemnity_severity_prior_year",
            "tm_paid_growth_annual",
            "tm_paid_trailing_year",
            "tm_paid_year_to_date",
        ]
    );

    // Every member the file names is one the kernel compiles, and a metric
    // that does not need a period compiles without one.
    let model = Arc::new(projection.model.clone());
    for binding in bindings.metrics.values() {
        for implementation in &binding.implementations {
            let period = json!([{
                "dimension": implementation.time,
                "granularity": "month",
                "dateRange": ["2026-01-01", "2026-03-31"],
            }]);
            for member in implementation.dimensions.values() {
                let query = json!({
                    "measures": [implementation.member],
                    "dimensions": [member],
                    "timeDimensions": period,
                });
                compiled(&model, &query.to_string(), DialectId::Presto).unwrap_or_else(|error| {
                    panic!("{} by {member}: {error:?}", implementation.member)
                });
            }
            let alone = json!({ "measures": [implementation.member] }).to_string();
            assert_eq!(
                compiled(&model, &alone, DialectId::Presto).is_err(),
                implementation.time_required,
                "{} without a period",
                implementation.member
            );
        }
    }
    insta::assert_snapshot!("bindings", serde_json::to_string_pretty(bindings).unwrap());
}

// scenario: P1-PROJ-009
#[test]
fn what_cannot_be_projected_is_refused_with_its_place() {
    // A catalogue with findings is not projected; its findings are the answer.
    let findings = refused(&[(TECHNICAL, "tm_paid_total", &|d| {
        d["input"] = json!("paid_sum")
    })]);
    assert_refused(&findings, "tm_paid_total", "/input", "unresolved");

    let findings = refused(&[
        (TECHNICAL, "tm_expense_share", &|d| {
            d["inputs"][0]["filter"][0]["operator"] = json!("contains");
        }),
        (TECHNICAL, "tm_expenses_prior_year", &|d| {
            d["input"]["filter"][0]["values"] = json!(["EXP\\ENSE"]);
        }),
        (TECHNICAL, "tm_paid_year_to_date", &|d| {
            d["input"] = json!({
                "name": "paid_total",
                "filter": [{ "member": "paid_at", "operator": "equals", "values": ["2026-01-01"] }],
            });
        }),
        // A filter on what is calculated, and on a field the measure's dataset does not reach.
        (TECHNICAL, "tm_paid_per_claim", &|d| {
            d["inputs"][0] = json!({
                "name": "tm_paid_growth_annual",
                "alias": "paid",
                "filter": [{ "member": "payment_type", "operator": "equals", "values": ["EXPENSE"] }],
            });
        }),
        (TECHNICAL, "tm_indemnity_severity", &|d| {
            d["denominator"] = json!({
                "name": "claim_count",
                "filter": [{ "member": "payment_type", "operator": "equals", "values": ["INDEMNITY"] }],
            });
        }),
        (DATASET, "claim_payments", &|d| {
            d["measures"][1]["filters"][0] =
                json!({ "field": "paid_amount", "operator": "gt", "values": ["many"] });
        }),
        (DATASET, "claims", &|d| {
            d["mandatory_filters"] =
                json!([{ "field": "cause_cd", "operator": "startsWith", "values": ["A"] }]);
        }),
    ]);
    assert_refused(
        &findings,
        "tm_expense_share",
        "/inputs/0/filter/0",
        "not_projectable",
    );
    assert_refused(
        &findings,
        "tm_expenses_prior_year",
        "/input/filter/0",
        "not_projectable",
    );
    assert_refused(
        &findings,
        "tm_paid_year_to_date",
        "/input/filter/0",
        "not_projectable",
    );
    assert_refused(
        &findings,
        "tm_paid_per_claim",
        "/inputs/0/filter",
        "not_projectable",
    );
    assert_refused(
        &findings,
        "tm_indemnity_severity",
        "/denominator/filter/0",
        "not_projectable",
    );
    assert_refused(
        &findings,
        "claim_payments",
        "/measures/1/filters/0",
        "not_projectable",
    );
    assert_refused(
        &findings,
        "claims",
        "/mandatory_filters/0",
        "not_projectable",
    );
    assert_eq!(findings.len(), 7, "{findings:#?}");
    let unreachable = findings
        .iter()
        .find(|finding| finding.id == "tm_indemnity_severity")
        .unwrap();
    assert_eq!(
        unreachable.issue.message,
        "`payment_type` is in `claim_payments`, which the dataset of `claim_count`, `claims`, does not reach"
    );

    // A mandatory filter on a field that is an expression.
    let findings = refused(&[(DATASET, "claim_payments", &|d| {
        d["mandatory_filters"][0] =
            json!({ "field": "payee_id", "operator": "gt", "values": ["0"] });
    })]);
    assert_refused(
        &findings,
        "claim_payments",
        "/mandatory_filters/0",
        "not_projectable",
    );
    assert_eq!(findings.len(), 1);

    // A name the projection would generate is already a member of the dataset.
    // What is built on the refused metric is not reported a second time.
    let findings = refused(&[(DATASET, "claim_payments", &|d| {
        d["measures"][3]["name"] = json!("tm_paid_total");
    })]);
    assert_refused(&findings, "tm_paid_total", "/id", "name_taken");
    assert_eq!(findings.len(), 1, "{findings:#?}");
}

// scenario: P1-PROJ-010
#[test]
fn the_same_assets_give_the_same_projection() {
    let documents = documents();
    let first = project(&catalogue_of(&documents)).unwrap();
    let mut reversed = documents.clone();
    reversed.reverse();
    let second = project(&catalogue_of(&reversed)).unwrap();
    assert_eq!(first, second);
    assert_eq!(to_yaml(&first.model), to_yaml(&second.model));
    assert_eq!(
        serde_json::to_string(&first.bindings).unwrap(),
        serde_json::to_string(&second.bindings).unwrap()
    );
}

// scenario: P1-PROJ-012
#[test]
fn an_input_that_counts_as_zero_is_wrapped_where_the_calculation_reads_it() {
    let projection = projected(&[]);
    let model = Arc::new(projection.model);
    let payments = model
        .cubes
        .iter()
        .find(|cube| cube.name == "claim_payments")
        .unwrap();
    let sql_of = |name: &str| {
        payments
            .measures
            .iter()
            .find(|measure| measure.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .sql
            .clone()
            .unwrap()
    };
    // Only the input that says so; the helper it reads is as it would be.
    assert_eq!(
        sql_of("tm_paid_net_of_expenses"),
        "({paid_total} - COALESCE({tm_paid_net_of_expenses__expenses_filtered}, 0))"
    );
    assert_eq!(
        sql_of("tm_paid_net_of_expenses__expenses_filtered"),
        sql_of("tm_expense_share__expenses_filtered")
    );
    // A numerator; the denominator still gives no value where it is zero.
    assert_eq!(
        sql_of("tm_expenses_per_claim"),
        "COALESCE({tm_expenses_per_claim__numerator_filtered}, 0) / NULLIF({claims.claim_count}, 0)"
    );
    // Presto and Doris are given the zero in the statement. Druid would drop
    // it around a filtered sum, so the kernel refuses that for Druid by name.
    for metric in ["tm_paid_net_of_expenses", "tm_expenses_per_claim"] {
        for dialect in DIALECTS {
            if refused_there(&model, metric, dialect) {
                continue;
            }
            let sql = sql(&model, metric, dialect);
            assert!(
                sql.contains("COALESCE(sum(") && sql.contains(", 0)"),
                "{metric} on {dialect:?}: {sql}"
            );
        }
    }

    // An input that is shifted in time, and one that is another metric.
    let projection = projected(&[
        (TECHNICAL, "tm_paid_growth_annual", &|d| {
            d["expr"] = json!("paid - paid_prior");
            d["inputs"][1]["fill_nulls_with"] = json!(0);
        }),
        (TECHNICAL, "tm_expense_share", &|d| {
            d["inputs"][0] =
                json!({ "name": "tm_paid_total", "alias": "expenses", "fill_nulls_with": 0 });
        }),
    ]);
    let model = Arc::new(projection.model);
    let payments = model
        .cubes
        .iter()
        .find(|cube| cube.name == "claim_payments")
        .unwrap();
    let measure = |name: &str| {
        payments
            .measures
            .iter()
            .find(|measure| measure.name == name)
            .unwrap()
    };
    let growth = measure("tm_paid_growth_annual");
    assert_eq!(
        growth.sql.as_deref(),
        Some("({paid_total} - COALESCE({tm_paid_growth_annual__paid_prior_shifted}, 0))")
    );
    assert_eq!(growth.multi_stage, Some(true));
    assert_eq!(
        measure("tm_expense_share").sql.as_deref(),
        Some("(COALESCE({tm_paid_total}, 0) / NULLIF({paid_total}, 0))")
    );
    // A shifted input and a sum that is not filtered keep their zero on Druid
    // too: the three engines are given it.
    for dialect in DIALECTS {
        for metric in ["tm_paid_growth_annual", "tm_expense_share"] {
            let sql = sql(&model, metric, dialect);
            assert!(sql.contains("COALESCE("), "{metric} on {dialect:?}: {sql}");
        }
    }
}

// scenario: P1-PROJ-013
#[test]
fn a_one_to_many_join_is_projected_as_the_kernel_writes_it() {
    let projection = projected(&[(DATASET, "claims", &|document| {
        document["joins"][0]["relationship"] = json!("one_to_many")
    })]);
    let model = Arc::new(projection.model.clone());
    assert_eq!(validate_model(&model), [], "the kernel's own validation");

    let claims = model
        .cubes
        .iter()
        .find(|cube| cube.name == "claims")
        .expect("the dataset is a cube");
    assert_eq!(claims.joins[0].name, "policies");
    assert_eq!(
        claims.joins[0].relationship,
        pp_cube_model::Relationship::OneToMany
    );

    // A measure of the cube the join repeats is aggregated over its distinct
    // keys, on the two engines that admit the join.
    let query = json!({
        "measures": ["claims.claim_count"],
        "dimensions": ["policies.product_cd"],
    })
    .to_string();
    for dialect in [DialectId::Presto, DialectId::Doris] {
        let sql = compiled(&model, &query, dialect)
            .unwrap_or_else(|error| panic!("{dialect:?}: {error:?}"))
            .sql;
        assert!(sql.contains("DISTINCT"), "{dialect:?}: {sql}");
    }
}
