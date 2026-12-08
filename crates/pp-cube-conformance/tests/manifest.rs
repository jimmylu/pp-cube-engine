use std::process::{Command, Output};

use pp_cube_compile::DialectId;
use pp_cube_conformance::{render, Case};
use serde_json::Value;

fn emit(dialect: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_execution-cases"))
        .arg(dialect)
        .output()
        .expect("start the emitter")
}

// scenario: B0-EXEC-001
// scenario: B2-EXEC-001
#[test]
fn doris_manifest_is_stable_and_complete() {
    let first = emit("doris");
    assert!(first.status.success());
    assert_eq!(first.stdout, emit("doris").stdout);
    let manifest: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(manifest["schema"], 1);
    assert_eq!(manifest["dialect"], "doris");
    let cases = manifest["cases"].as_array().unwrap();
    let scenario = |id: &str| cases.iter().filter(|c| c["scenario"] == id).count();
    assert_eq!(
        (
            cases.len(),
            scenario("B0-DORIS-010"),
            scenario("B0-DORIS-002"),
            scenario("B0-DORIS-011"),
            scenario("B2-DORIS-001")
        ),
        (101, 14, 81, 1, 5)
    );
    let mut names = std::collections::BTreeSet::new();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        assert!(names.insert(name), "{name} is declared twice");
        assert!(!case["fixture"].as_array().unwrap().is_empty(), "{name}");
        // One SELECT, or one preceded by common table expressions.
        let sql = case["sql"].as_str().unwrap();
        assert!(
            sql.starts_with("SELECT") || sql.starts_with(" WITH \n"),
            "{name}"
        );
        let params = case["params"].as_array().unwrap();
        assert_eq!(
            case["sql"].as_str().unwrap().matches('?').count(),
            params.len(),
            "{name}"
        );
        for param in params {
            assert_eq!(param["type"], "text", "{name}");
            assert!(param["value"].is_string(), "{name}");
        }
        let columns = case["columns"].as_array().unwrap();
        let rows = case["rows"].as_array().unwrap();
        // Only the page past the last group expects no rows.
        assert_eq!(rows.is_empty(), name == "page_past_last_group", "{name}");
        for row in rows {
            assert_eq!(row.as_array().unwrap().len(), columns.len(), "{name}");
        }
    }
    assert_eq!(cases[0]["rows"][0][0]["timestamp"], "2026-10-01T00:00:00");
}

fn golden_text(dialect: &str) -> String {
    let manifest: Value =
        serde_json::from_str(&pp_cube_conformance::manifest(dialect).unwrap()).unwrap();
    let mut text = String::new();
    for case in manifest["cases"].as_array().unwrap() {
        let values: Vec<_> = case["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|param| param["value"].to_string())
            .collect();
        text.push_str(&format!(
            "-- {}\n{}\n-- parameters: [{}]\n\n",
            case["name"].as_str().unwrap(),
            case["sql"].as_str().unwrap(),
            values.join(", ")
        ));
    }
    text
}

// scenario: B0-EXEC-003
// scenario: B0-DORIS-001
#[test]
fn doris_cases_match_their_goldens() {
    insta::assert_snapshot!("doris_cases", golden_text("doris"));
}

// scenario: B0-EXEC-004
// scenario: B0-PRESTO-017
// scenario: B2-EXEC-001
#[test]
fn presto_shares_the_doris_cases_and_matches_its_goldens() {
    let manifest = |dialect: &str| -> Value {
        serde_json::from_str(&pp_cube_conformance::manifest(dialect).unwrap()).unwrap()
    };
    let (doris, presto) = (manifest("doris"), manifest("presto"));
    let (doris_cases, presto_cases) = (
        doris["cases"].as_array().unwrap(),
        presto["cases"].as_array().unwrap(),
    );
    assert_eq!(presto_cases.len(), 101);
    assert_eq!(doris_cases.len(), presto_cases.len());
    // Same questions and the same answers on both engines; only SQL and fixtures differ.
    for (doris, presto) in doris_cases.iter().zip(presto_cases) {
        let name = presto["name"].as_str().unwrap();
        for field in ["name", "columns", "rows"] {
            assert_eq!(doris[field], presto[field], "{name}: {field}");
        }
        let expected = if name.starts_with("one_to_many") {
            "B2-PRESTO-001"
        } else {
            "B0-PRESTO-003"
        };
        assert_eq!(presto["scenario"], expected, "{name}");
        assert_ne!(doris["sql"], presto["sql"], "{name}");
        assert!(presto["sql"].as_str().unwrap().contains('"'), "{name}");
        assert!(
            presto["fixture"][0].as_str().unwrap().contains("memory.dw"),
            "{name}"
        );
    }
    // Doris needs no session property; Presto pagination needs exactly this one.
    assert_eq!(doris["session"], serde_json::json!({}));
    assert_eq!(
        presto["session"],
        serde_json::json!({"offset_clause_enabled": "true"})
    );
    let paginated: Vec<_> = presto_cases
        .iter()
        .filter(|case| case["sql"].as_str().unwrap().contains("\nOFFSET "))
        .map(|case| case["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        paginated,
        [
            "order_limit_offset",
            "page_past_last_group",
            "multi_fact_page",
            "ungrouped_joined_page"
        ]
    );
    insta::assert_snapshot!("presto_cases", golden_text("presto"));
}

// scenario: B0-EXEC-002
#[test]
fn unusable_requests_emit_no_manifest() {
    for (dialect, named) in [("trino", "trino"), ("oracle", "oracle")] {
        let output = emit(dialect);
        assert!(!output.status.success(), "{dialect}");
        assert!(output.stdout.is_empty(), "{dialect}");
        assert!(String::from_utf8_lossy(&output.stderr).contains(named));
    }
    let model = "cubes:\n  - name: sales\n    sql_table: dw.sales_dtl\n    data_source: warehouse\n    measures:\n      - { name: amount, type: sum, sql: \"{CUBE}.amount\" }\n";
    let good = Case {
        name: "good",
        scenario: "B0-DORIS-010",
        fixture: &["SELECT 1"],
        query: r#"{"measures":["sales.amount"]}"#.into(),
        timezone: "UTC",
        security: "",
        columns: vec!["sales__amount".into()],
        rows: vec![],
    };
    assert!(render(
        DialectId::Doris,
        "doris",
        model,
        std::slice::from_ref(&good)
    )
    .is_ok());
    let error = render(DialectId::Doris, "doris", model, &[]).unwrap_err();
    assert!(error.contains("`doris` has no execution cases"), "{error}");
    let broken = Case {
        name: "broken",
        query: r#"{"measures":["sales.missing"]}"#.into(),
        ..good.clone()
    };
    let error = render(DialectId::Doris, "doris", model, &[good.clone(), broken]).unwrap_err();
    assert!(error.contains("`broken`"), "{error}");
    let error = render(DialectId::Doris, "doris", model, &[good.clone(), good]).unwrap_err();
    assert!(error.contains("duplicate"), "{error}");
}

// scenario: B0-EXEC-005
#[test]
fn the_sources_manifest_adds_what_cube_core_needs_and_changes_nothing_else() {
    let plain = emit("presto");
    let output = Command::new(env!("CARGO_BIN_EXE_execution-cases"))
        .args(["presto", "--sources"])
        .output()
        .expect("start the emitter");
    assert!(output.status.success());
    let mut sources: Value = serde_json::from_slice(&output.stdout).unwrap();
    // The model is the text the cases were compiled against, and it loads.
    let model = sources["model"].as_str().unwrap().to_owned();
    let loaded = pp_cube_model::load_yaml(&model).unwrap();
    assert!(loaded.cubes.iter().any(|cube| cube.name == "sales"));
    assert_eq!(sources["data_sources"], serde_json::json!(["warehouse"]));
    for case in sources["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        // The query is Cube's own format and loads as written.
        assert!(
            pp_cube_model::load_query(&case["query"].to_string()).is_ok(),
            "{name}"
        );
        assert!(case["timezone"].is_string(), "{name}");
        let filters = case["security_filters"].as_array().unwrap();
        assert_eq!(filters.is_empty(), !name.starts_with("security"), "{name}");
        let wrapped = serde_json::json!({ "filters": filters }).to_string();
        assert!(pp_cube_model::load_query(&wrapped).is_ok(), "{name}");
    }
    // Without the added fields it is exactly the plain manifest, so tiers that
    // read the plain manifest are unaffected.
    let document = sources.as_object_mut().unwrap();
    document.remove("model");
    document.remove("data_sources");
    for case in document["cases"].as_array_mut().unwrap() {
        let case = case.as_object_mut().unwrap();
        for field in ["query", "timezone", "security_filters"] {
            assert!(case.remove(field).is_some());
        }
    }
    let plain: Value = serde_json::from_slice(&plain.stdout).unwrap();
    assert_eq!(sources, plain);
    for arguments in [
        vec!["presto", "--other"],
        vec!["presto", "--sources", "extra"],
        vec![],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_execution-cases"))
            .args(&arguments)
            .output()
            .unwrap();
        assert!(
            !output.status.success() && output.stdout.is_empty(),
            "{arguments:?}"
        );
    }
}

// scenario: B0-EXEC-006
// scenario: B0-DRUID-001
// scenario: B0-DRUID-002
// scenario: B2-DRUID-001
#[test]
fn druid_manifest_holds_the_cases_its_dialect_compiles_and_lists_the_rest() {
    let manifest = |dialect: &str| -> Value {
        serde_json::from_str(&pp_cube_conformance::manifest(dialect).unwrap()).unwrap()
    };
    assert_eq!(emit("druid").stdout, emit("druid").stdout);
    let (druid, presto) = (manifest("druid"), manifest("presto"));
    let (druid_cases, presto_cases) = (
        druid["cases"].as_array().unwrap(),
        presto["cases"].as_array().unwrap(),
    );
    // Every case is either in the manifest or refused with a reason.
    let support = pp_cube_conformance::druid_support().unwrap();
    assert_eq!(support.len(), presto_cases.len());
    let compiled: Vec<_> = support
        .iter()
        .filter(|(_, outcome)| outcome == "compiled")
        .map(|(name, _)| *name)
        .collect();
    let names: Vec<_> = druid_cases
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, compiled);
    assert_eq!(names.len(), 92);
    // A join from a dimension's dataset to a fact is admitted on Presto and
    // Doris only; Druid refuses every case that needs one, by name.
    let refused_join: Vec<_> = support
        .iter()
        .filter(|(name, _)| name.starts_with("one_to_many"))
        .collect();
    assert_eq!(refused_join.len(), 5);
    for (name, outcome) in &refused_join {
        assert!(
            outcome.contains("one_to_many") && outcome.contains("druid"),
            "{name}: {outcome}"
        );
    }
    assert!(support
        .iter()
        .all(|(_, outcome)| outcome == "compiled" || outcome.starts_with("unsupported: ")));
    // The same questions and answers as the other engines, for the part it answers.
    for case in druid_cases {
        let name = case["name"].as_str().unwrap();
        let other = presto_cases.iter().find(|c| c["name"] == name).unwrap();
        for field in ["columns", "rows"] {
            assert_eq!(case[field], other[field], "{name}: {field}");
        }
        assert_eq!(case["scenario"], "B0-DRUID-004", "{name}");
        let sql = case["sql"].as_str().unwrap();
        // Druid's own schema, never the shared one.
        assert!(!sql.contains("dw."), "{name}");
        assert!(sql.contains("druid."), "{name}");
        assert_eq!(
            sql.matches('?').count(),
            case["params"].as_array().unwrap().len(),
            "{name}"
        );
        // A fixture replaces whole datasources with inline rows.
        for statement in case["fixture"].as_array().unwrap() {
            let statement = statement.as_str().unwrap();
            assert!(
                statement.starts_with("REPLACE INTO \"") && statement.contains("EXTERN("),
                "{name}"
            );
        }
    }
    // Exact distinct counts are asked of the engine for every statement.
    assert_eq!(
        druid["session"],
        serde_json::json!({"useApproximateCountDistinct": "false"})
    );
    let matrix: String = support
        .iter()
        .map(|(name, outcome)| format!("{name:<34} {outcome}\n"))
        .collect();
    insta::assert_snapshot!("druid_support", matrix);
    insta::assert_snapshot!("druid_cases", golden_text("druid"));
}

// scenario: B0-EXEC-007
#[test]
fn only_druid_cases_state_a_relation_to_cube_core_and_only_the_reviewed_ones() {
    let sources = |dialect: &str| -> Value {
        serde_json::from_str(&pp_cube_conformance::manifest_with_sources(dialect).unwrap()).unwrap()
    };
    let mut druid = sources("druid");
    let stated: Vec<(String, String)> = druid["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|case| {
            let relation = case.get("cube_core")?.as_str().unwrap().to_owned();
            Some((case["name"].as_str().unwrap().to_owned(), relation))
        })
        .collect();
    let stated: Vec<(&str, &str)> = stated
        .iter()
        .map(|(name, relation)| (name.as_str(), relation.as_str()))
        .collect();
    // Cube's Druid dialect has no approximate count and no date bin; it writes
    // an interval Druid rejects, and merges several SELECT statements in a way Druid
    // rejects. Everything else must equal Cube Core's SQL.
    let refused: Vec<&str> = stated
        .iter()
        .filter(|(_, relation)| *relation == "refuses")
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        refused,
        [
            "approximate_distinct_count",
            "granularity_of_two_days",
            "granularity_of_two_quarters"
        ]
    );
    let cases = druid["cases"].as_array().unwrap();
    for case in cases {
        let (name, sql) = (
            case["name"].as_str().unwrap(),
            case["sql"].as_str().unwrap(),
        );
        let differs = stated.contains(&(name, "differs"));
        // Several SELECT statements over shared keys, interval arithmetic and a
        // rolling window are where the kernel leaves Cube Core, and nowhere else.
        let beyond = sql.contains("FULL JOIN")
            || sql.contains("INTERVAL '")
            || sql.contains("\"rolling_source\"");
        assert_eq!(differs, beyond, "{name}");
    }
    assert_eq!(stated.len(), 3 + 28);
    assert!(sources("presto")["cases"]
        .as_array()
        .unwrap()
        .iter()
        .all(|case| case.get("cube_core").is_none()));
    // Without sources and relations it is the plain manifest.
    let document = druid.as_object_mut().unwrap();
    document.remove("model");
    document.remove("data_sources");
    for case in document["cases"].as_array_mut().unwrap() {
        let case = case.as_object_mut().unwrap();
        for field in ["query", "timezone", "security_filters"] {
            assert!(case.remove(field).is_some());
        }
        case.remove("cube_core");
    }
    let plain: Value =
        serde_json::from_str(&pp_cube_conformance::manifest("druid").unwrap()).unwrap();
    assert_eq!(druid, plain);
}

/// The public design states what the checks measure. These are the figures it
/// gives; a case added, or a relation to Cube Core changed, has to change the
/// design in the same change.
#[test]
fn the_design_states_the_figures_the_manifests_give() {
    let count = |dialect: &str| -> (usize, usize, usize) {
        let text = pp_cube_conformance::manifest_with_sources(dialect).unwrap();
        let manifest: Value = serde_json::from_str(&text).unwrap();
        let cases = manifest["cases"].as_array().unwrap();
        let stated = |relation: &str| cases.iter().filter(|c| c["cube_core"] == relation).count();
        (cases.len(), stated("refuses"), stated("differs"))
    };
    assert_eq!(count("presto"), (101, 0, 0));
    assert_eq!(count("doris").0, 101);
    let (druid, refuses, differs) = count("druid");
    assert_eq!((druid, refuses, differs), (92, 3, 28));
    assert_eq!(druid - refuses - differs, 61);
    let read = |name: &str| {
        let path = format!("{}/../../docs/design/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(path).unwrap()
    };
    let design = read("engine-design.md");
    assert!(design.contains("Druid 26.0 executes ninety-two and refuses the other nine"));
    assert!(design.contains("On Druid sixty-one are equal; Cube Core refuses three and writes SQL Druid rejects for twenty-eight"));
    let kernel = read("engine-kernel.md");
    assert!(kernel.contains("Presto 101 of 101, Doris 101 of 101, Druid 92 of 101"));
    assert!(kernel.contains("sixty-one equal, three refused, twenty-eight different"));
    // The semantic layer design keeps its order of work: existing data last.
    let layer = read("semantic-layer.md");
    let phases: Vec<usize> = ["| P1 ", "| P2 ", "| P3 ", "| P4 ", "| P5 Existing data"]
        .iter()
        .map(|phase| layer.find(phase).unwrap_or_else(|| panic!("{phase}")))
        .collect();
    assert!(phases.windows(2).all(|pair| pair[0] < pair[1]));
}

/// The design is held to the workspace it describes: a crate added without a
/// line in the kernel design's tree, or a section added to a document and
/// not to its translation, fails here.
#[test]
fn the_design_names_every_crate_and_each_document_has_its_translation() {
    let root = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| {
        std::fs::read_to_string(format!("{root}/{path}")).unwrap_or_else(|_| panic!("{path}"))
    };
    let kernel = read("docs/design/engine-kernel.md");
    let tree = kernel
        .split("```text")
        .nth(1)
        .and_then(|rest| rest.split("```").next())
        .expect("the workspace tree of 5.3");
    let mut crates: Vec<String> = std::fs::read_dir(format!("{root}/crates"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    crates.sort();
    assert!(crates.len() >= 8, "{crates:?}");
    for name in &crates {
        assert!(
            tree.contains(&format!("── {name} ")),
            "`{name}` is not in the tree of 5.3"
        );
        // And in the table of dependencies under it.
        assert!(
            kernel.contains(&format!("| `{name}`")) || kernel.contains(&format!("`{name}` |")),
            "{name}"
        );
    }
    let listed = tree.lines().filter(|line| line.contains("── pp-")).count();
    assert_eq!(
        listed,
        crates.len(),
        "the tree lists a crate that is not there"
    );

    let headings = |text: &str| text.lines().filter(|line| line.starts_with('#')).count();
    for name in [
        "engine-design",
        "engine-kernel",
        "semantic-layer",
        "product",
    ] {
        let original = read(&format!("docs/design/{name}.md"));
        let translation = read(&format!("docs/design/cn/{name}_cn.md"));
        assert_eq!(headings(&translation), headings(&original), "{name}");
        assert!(
            translation.contains(&format!("(../{name}.md)")),
            "{name}_cn.md says which document it translates"
        );
        // The same version in both.
        let version = |text: &str| {
            text.lines()
                .find_map(|line| {
                    let cells: Vec<&str> = line.split('|').map(str::trim).collect();
                    (cells.len() > 2 && (cells[1] == "Version" || cells[1] == "版本")).then(|| {
                        cells[2]
                            .chars()
                            .take_while(|c| c.is_ascii_digit() || *c == '.')
                            .collect::<String>()
                    })
                })
                .unwrap_or_default()
        };
        assert!(!version(&original).is_empty(), "{name} states its version");
        assert_eq!(version(&translation), version(&original), "{name}");
    }
}
