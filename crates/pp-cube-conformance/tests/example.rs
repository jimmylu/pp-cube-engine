//! The runnable example under `examples/insurance-analytics` asks what the
//! property-insurance scenario asks. Its model, questions and expected answers
//! are copies a reader can run; this keeps the copies true without a JVM, a
//! service or a warehouse.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use pp_cube_compile::{compile, CompileContext, CompileError, DialectId};
use pp_cube_model::{assemble, load_query, load_yaml, ModelFile};
use serde_json::Value;

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/insurance-analytics")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The files of the one version in the example's store, as the service reads them.
fn published() -> Vec<(String, String)> {
    let version = example().join("model-store/property/models/2026-11");
    assert!(read(&version.join("manifest.json")).contains("\"schema\": 1"));
    let mut files = Vec::new();
    for folder in ["cubes", "views"] {
        let mut entries: Vec<_> = std::fs::read_dir(version.join(folder))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            let name = path.file_name().unwrap().to_str().unwrap();
            files.push((format!("{folder}/{name}"), read(&path)));
        }
    }
    files
}

// scenario: B1-CLIENT-001
#[test]
fn the_example_asks_the_insurance_scenario_and_expects_its_answers() {
    // The published model is the scenario's model, one cube or view a file.
    let files = published();
    let files: Vec<ModelFile<'_>> = files
        .iter()
        .map(|(path, text)| ModelFile { path, text })
        .collect();
    let model = assemble(&files).expect("the example's store holds a model");
    // A store lists its files by name; the scenario's file has its own order.
    let mut scenario = load_yaml(include_str!("../fixtures/insurance.yaml")).unwrap();
    scenario.cubes.sort_by(|a, b| a.name.cmp(&b.name));
    scenario.views.sort_by(|a, b| a.name.cmp(&b.name));
    let mut model = model;
    model.cubes.sort_by(|a, b| a.name.cmp(&b.name));
    model.views.sort_by(|a, b| a.name.cmp(&b.name));
    assert!(
        model == scenario,
        "the example's model is not the scenario's"
    );
    let model = Arc::new(model);

    let portal: Value = serde_json::from_str(&read(&example().join("portal.json"))).unwrap();
    assert_eq!(portal["modelVersion"], "property/2026-11");
    assert_eq!(portal["dialect"], "presto");
    let manifest: Value =
        serde_json::from_str(&pp_cube_conformance::manifest_with_sources("presto").unwrap())
            .unwrap();
    let case = |name: &str| {
        let cases = manifest["cases"].as_array().unwrap();
        cases.iter().find(|case| case["name"] == name).cloned()
    };

    let (mut answered, mut refused, mut restricted) = (0, 0, 0);
    for user in portal["users"].as_array().unwrap() {
        let rules = user["rowFilters"].as_array().unwrap();
        let security_filters = load_query(&serde_json::json!({ "filters": rules }).to_string())
            .unwrap()
            .filters;
        for question in user["questions"].as_array().unwrap() {
            let name = question["name"].as_str().unwrap();
            let who = format!("{}/{name}", user["name"].as_str().unwrap());
            let query = load_query(&question["query"].to_string())
                .unwrap_or_else(|error| panic!("{who}: {error}"));
            let context = CompileContext {
                request_id: String::new(),
                dialect: DialectId::Presto,
                timezone: portal["timezone"].as_str().unwrap().into(),
                security_filters: security_filters.clone(),
            };
            let compiled = compile(&model, &query, &context);
            if let Some(known) = question.get("refused") {
                // What the example shows a caller doing with a refusal, by its kind.
                let kind = match compiled {
                    Err(CompileError::Unsupported(_)) => "UNSUPPORTED",
                    Err(CompileError::Query(_)) => "QUERY",
                    other => panic!("{who}: {other:?}"),
                };
                assert_eq!(known["kind"], kind, "{who}");
                assert!(question.get("expect").is_none(), "{who}");
                refused += 1;
                continue;
            }
            let compiled = compiled.unwrap_or_else(|error| panic!("{who}: {error}"));
            let expect = &question["expect"];
            let columns: Vec<&str> = compiled.columns.iter().map(|c| c.alias.as_str()).collect();
            assert_eq!(expect["columns"], serde_json::json!(columns), "{who}");
            // The same question as the executed case of that name, and its rows:
            // those were worked out by hand and run on the engines.
            let executed = if rules.is_empty() {
                case(name)
            } else {
                restricted += 1;
                None
            };
            if let Some(executed) = executed {
                assert_eq!(question["query"], executed["query"], "{who}");
                assert_eq!(expect["rows"], executed["rows"], "{who}");
                assert!(executed["security_filters"].as_array().unwrap().is_empty());
            }
            answered += 1;
        }
    }
    // A user with a rule asks the question of the security case, under its rule.
    let east = &portal["users"][3];
    let secured = case("security_region_across_facts").unwrap();
    assert_eq!(east["rowFilters"], secured["security_filters"]);
    assert_eq!(east["questions"][0]["query"], secured["query"]);
    assert_eq!(east["questions"][0]["expect"]["rows"], secured["rows"]);
    assert_eq!((answered, refused, restricted), (15, 2, 2));
}

// scenario: B1-CLIENT-002
#[test]
fn the_example_runs_the_service_as_the_shipped_deployment_does() {
    // The example is a deployment in small: its service takes the arguments of
    // deploy/kubernetes.yaml, but for how often it reads its store.
    let arguments = |text: &str, key: &str| -> Vec<String> {
        text.lines()
            .skip_while(|line| line.trim() != key)
            .skip(1)
            .map_while(|line| line.trim().strip_prefix("- \""))
            .map(|rest| rest.strip_suffix('"').unwrap().to_owned())
            .collect()
    };
    let compose = arguments(&read(&example().join("docker-compose.yaml")), "command:");
    let shipped = arguments(
        &read(&example().join("../../deploy/kubernetes.yaml")),
        "args:",
    );
    assert!(compose.len() > 10 && shipped.len() > compose.len());
    for pair in compose.chunks(2) {
        let (flag, value) = (&pair[0], &pair[1]);
        let at = shipped.iter().position(|a| a == flag).expect(flag);
        if flag == "--model-refresh-seconds" {
            continue;
        }
        assert_eq!(&shipped[at + 1], value, "{flag}");
    }
    // The Java client is built from the service's contract, not from a copy.
    let pom = read(&example().join("../../clients/java/pom.xml"));
    assert!(pom.contains(
        "<protoSourceRoot>${project.basedir}/../../crates/pp-cube-service/proto</protoSourceRoot>"
    ));
    let version = format!("<version>{}</version>", env!("CARGO_PKG_VERSION"));
    assert!(
        pom.contains(&version),
        "the client carries the kernel's version"
    );
    assert!(read(&example().join("app/pom.xml")).contains(&version));
    // A Java file lives where its package says, under the contract's own name.
    // javac does not insist on it, so a package named after something else
    // builds and runs; this is what notices.
    let mut sources = Vec::new();
    for root in ["../../clients/java/src", "app/src"] {
        collect(&example().join(root), &mut sources);
    }
    assert!(sources.len() >= 6, "{sources:?}");
    for path in &sources {
        let text = read(path);
        let declared = text
            .lines()
            .find_map(|line| line.strip_prefix("package "))
            .and_then(|rest| rest.strip_suffix(';'))
            .unwrap_or_else(|| panic!("{}: no package", path.display()));
        assert!(declared.starts_with("dev.ppcube."), "{}", path.display());
        let folder = path.parent().unwrap().to_str().unwrap().replace('\\', "/");
        let placed = format!("/java/{}", declared.replace('.', "/"));
        assert!(
            folder.ends_with(&placed),
            "{}: package {declared}",
            path.display()
        );
    }
    let contract = read(&example().join("../../crates/pp-cube-service/proto/engine.proto"));
    assert!(contract.contains("package ppcube.engine.v1;"));
    assert!(contract.contains("option java_package = \"dev.ppcube.engine.v1\";"));
}

// scenario: P2-CLIENT-001
#[test]
fn the_java_client_of_the_metric_service_is_built_from_its_contract() {
    // Generated from the metric service's own contract, beside the compile
    // service's and without removing it.
    let pom = read(&example().join("../../clients/java/pom.xml"));
    assert!(pom.contains(
        "<protoSourceRoot>${project.basedir}/../../crates/pp-semantic-service/proto</protoSourceRoot>"
    ));
    assert!(pom.contains("<include>metric.proto</include>"));
    assert!(pom.contains("<clearOutputDirectory>false</clearOutputDirectory>"));
    let contract = read(&example().join("../../crates/pp-semantic-service/proto/metric.proto"));
    assert!(contract.contains("package ppcube.metric.v1;"));
    assert!(contract.contains("option java_package = \"dev.ppcube.metric.v1\";"));

    // The typed layer reads every result the contract has: a case of a
    // `oneof`, a refusal code or a failure kind the client does not name
    // would be read as something else.
    let client = read(
        &example().join("../../clients/java/src/main/java/dev/ppcube/client/MetricClient.java"),
    );
    let values = |name: &str, prefix: &str| -> Vec<String> {
        let start = contract
            .find(&format!("enum {name} {{"))
            .unwrap_or_else(|| panic!("enum {name}"));
        contract[start..]
            .lines()
            .skip(1)
            .take_while(|line| !line.starts_with('}'))
            .filter_map(|line| line.trim().split(' ').next().map(str::to_owned))
            .filter(|value| value.starts_with(prefix) && !value.ends_with("_UNSPECIFIED"))
            .collect()
    };
    let refusals = values("RefusalCode", "REFUSAL_CODE_");
    let failures = values("FailureKind", "FAILURE_KIND_");
    assert_eq!((refusals.len(), failures.len()), (6, 5));
    for value in refusals.iter().chain(&failures) {
        assert!(client.contains(&format!("case {value}:")), "{value}");
    }
    for rpc in ["Compute", "Check", "ListMetrics", "GetMetric"] {
        assert!(contract.contains(&format!("rpc {rpc}(")), "{rpc}");
    }
    for call in [".compute(", ".check(", ".listMetrics(", ".getMetric("] {
        assert!(client.contains(call), "{call}");
    }
    // A token is not sent over a connection that is not encrypted.
    assert!(client.contains("A token is not sent over a plaintext connection"));
}

/// Every file under `folder`, by its path from there, with `/` between parts.
fn files_under(folder: &Path) -> std::collections::BTreeMap<String, String> {
    let mut found = Vec::new();
    collect_all(folder, &mut found);
    found
        .into_iter()
        .map(|path| {
            let key = path
                .strip_prefix(folder)
                .unwrap()
                .to_str()
                .unwrap()
                .replace('\\', "/");
            (key, read(&path))
        })
        .collect()
}

fn collect_all(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_all(&path, found);
        } else {
            found.push(path);
        }
    }
}

// scenario: P2-CLIENT-002
#[test]
fn the_example_asks_metrics_of_a_release_its_store_holds() {
    use pp_semantic_metric::{parse, plan, RefusalCode};
    use pp_semantic_release::{build, AssetFile};

    let portal: Value = serde_json::from_str(&read(&example().join("portal.json"))).unwrap();
    let metrics = &portal["metrics"];
    let (line, version) = (
        metrics["businessLine"].as_str().unwrap(),
        metrics["version"].as_str().unwrap(),
    );
    let store = example().join("model-store").join(line);

    // The assets of the line are the ones the execution cases are on, whose
    // answers were worked out by hand and run on the engines.
    let assets = files_under(&store.join("assets"));
    let known: std::collections::BTreeMap<String, String> = pp_cube_conformance::semantic::ASSETS
        .iter()
        .map(|(_, place, text)| (format!("{place}.yaml"), (*text).to_owned()))
        .collect();
    assert!(
        assets == known,
        "the example's assets are not the executed ones"
    );

    // What the store holds of the release is what a release of those assets
    // writes, byte for byte: nobody edited it, and nothing is beside it.
    let files: Vec<AssetFile> = assets
        .iter()
        .map(|(path, text)| AssetFile {
            path: path.clone(),
            text: text.clone(),
        })
        .collect();
    let release = build(version, &files).unwrap_or_else(|error| panic!("{error}"));
    let mut written = release.files.clone();
    written.insert(release.manifest.0.clone(), release.manifest.1.clone());
    let mut held = std::collections::BTreeMap::new();
    for part in ["releases", "models"] {
        for (path, text) in files_under(&store.join(part)) {
            held.insert(format!("{part}/{path}"), text);
        }
    }
    let names = |files: &std::collections::BTreeMap<String, String>| -> Vec<String> {
        files.keys().cloned().collect()
    };
    assert_eq!(names(&held), names(&written));
    for (path, text) in &written {
        assert!(held[path] == *text, "{path} is not what the release writes");
    }

    // Each question is planned on that release as the example expects it to
    // be answered, or refused as it expects.
    let bindings =
        pp_semantic_projection::Bindings::read(&held[&format!("releases/{version}/bindings.json")])
            .unwrap();
    let manifest: Value =
        serde_json::from_str(&pp_cube_conformance::manifest_with_sources("presto").unwrap())
            .unwrap();
    let executed = |name: &str| -> Value {
        manifest["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["name"] == name)
            .unwrap_or_else(|| panic!("{name}"))["rows"]
            .clone()
    };
    let (mut answered, mut refused) = (0, 0);
    for question in metrics["questions"].as_array().unwrap() {
        let name = question["name"].as_str().unwrap();
        let query = parse(&question["query"].to_string()).unwrap_or_else(|e| panic!("{name}: {e}"));
        match (plan(&bindings, &query), question.get("refused")) {
            (Ok(planned), None) => {
                let expect = &question["expect"];
                assert_eq!(
                    expect["implementation"], planned.implementation.technical_metric,
                    "{name}"
                );
                let columns: Vec<&str> = planned
                    .columns
                    .iter()
                    .map(|column| column.id.as_str())
                    .collect();
                assert_eq!(expect["columns"], serde_json::json!(columns), "{name}");
                assert!(!expect["rows"].as_array().unwrap().is_empty(), "{name}");
                answered += 1;
            }
            (Err(refusal), Some(known)) => {
                let code = match refusal.code {
                    RefusalCode::NoImplementation => "NO_IMPLEMENTATION",
                    RefusalCode::UnknownDimension => "UNKNOWN_DIMENSION",
                    other => panic!("{name}: {other:?}"),
                };
                assert_eq!(known["code"], code, "{name}");
                if let Some(at) = known.get("at") {
                    assert_eq!(Some(at.as_str().unwrap()), refusal.at.as_deref(), "{name}");
                }
                if let Some(reason) = known.get("reason") {
                    let considered = serde_json::to_string(&refusal.considered).unwrap();
                    assert!(
                        considered.contains(&format!("\"{}\"", reason.as_str().unwrap())),
                        "{name}: {considered}"
                    );
                }
                assert!(known["then"].as_str().is_some_and(|then| !then.is_empty()));
                refused += 1;
            }
            (planned, known) => panic!("{name}: {planned:?} against {known:?}"),
        }
    }
    assert_eq!((answered, refused), (3, 2));
    // Two of the answers are those of executed cases of the same metric, by
    // the same dimension, asked there by member.
    let question = |name: &str| -> Value {
        metrics["questions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|question| question["name"] == name)
            .unwrap()["expect"]["rows"]
            .clone()
    };
    assert_eq!(question("m_paid_by_line"), executed("sl_paid_by_line"));
    assert_eq!(
        question("m_severity_by_line_2026"),
        executed("sl_indemnity_severity_by_line")
    );

    // The example's metric service is the shipped deployment's, in small:
    // the same binary of the same image, with the manifest's arguments.
    let arguments = |text: &str, key: &str, after: &str| -> Vec<String> {
        text.lines()
            .skip_while(|line| !line.starts_with(after))
            .skip_while(|line| line.trim() != key)
            .skip(1)
            .map_while(|line| line.trim().strip_prefix("- \""))
            .map(|rest| rest.strip_suffix('"').unwrap().to_owned())
            .collect()
    };
    let compose = read(&example().join("docker-compose.yaml"));
    let shipped = read(&example().join("../../deploy/metric-service.yaml"));
    let (ours, theirs) = (
        arguments(&compose, "command:", "  metrics:"),
        arguments(&shipped, "args:", "kind: Deployment"),
    );
    assert!(ours.len() >= 14 && theirs.len() >= ours.len(), "{ours:?}");
    for pair in ours.chunks(2) {
        let at = theirs.iter().position(|a| *a == pair[0]).expect(&pair[0]);
        assert_eq!(theirs[at + 1], pair[1], "{}", pair[0]);
    }
    let binary = "/usr/local/bin/ppcube-metric-service";
    assert!(compose.contains(&format!("entrypoint: [\"{binary}\"]")));
    assert!(shipped.contains(&format!("command: [\"{binary}\"]")));
    // Its connection file holds no secret, and names the example's warehouse.
    let connections = read(&example().join("metrics/connections.yaml"));
    assert!(connections.contains("url: http://warehouse:8080"));
    assert!(!connections
        .lines()
        .any(|line| !line.trim_start().starts_with('#') && line.contains("_file:")));
}

// scenario: B1-CLIENT-003
#[test]
fn the_python_client_is_built_from_the_contract_and_asks_the_same_questions() {
    let client = example().join("../../clients/python");
    // The stubs come from the service's contract at build time; no copy is kept.
    let generate = read(&client.join("generate.py"));
    assert!(generate.contains("HERE.parents[1] / 'crates' / 'pp-cube-service' / 'proto'"));
    assert!(read(&client.join("setup.py")).contains("generate()"));
    assert!(
        read(&example().join("../../.gitignore")).contains("/clients/python/src/ppcube/_contract/")
    );
    for entry in std::fs::read_dir(&client).unwrap() {
        let name = entry.unwrap().file_name();
        assert!(!name.to_str().unwrap().ends_with(".proto"), "{name:?}");
    }
    // It carries the kernel's version, in its metadata and in the module.
    let version = env!("CARGO_PKG_VERSION");
    assert!(read(&client.join("pyproject.toml")).contains(&format!("version = \"{version}\"")));
    let module = read(&client.join("src/ppcube/__init__.py"));
    assert!(module.contains(&format!("__version__ = '{version}'")));
    // The module is named after the contract's package, as the Java packages are.
    assert!(
        read(&client.join("src/ppcube/client.py")).contains("from ._contract import engine_pb2")
    );

    // The Python back end of the example is the Java one's twin: the same
    // file of users, rules, questions and answers, the same environment, and
    // the same sentence at the end.
    let python = read(&example().join("app-python/portal.py"));
    let java = read(&example().join("app/src/main/java/dev/ppcube/example/Portal.java"));
    for shared in [
        "PORTAL_FILE",
        "PPCUBE_TARGET",
        "PPCUBE_CA",
        "PPCUBE_TOKEN_FILE",
        "WAREHOUSE_URL",
        "WAREHOUSE_SQL",
        "questions asked: %d answered as expected, %d refused as expected, %d served from the cache",
        "example: PASSED",
        "example: FAILED",
    ] {
        assert!(python.contains(shared) && java.contains(shared), "{shared}");
    }
    // Parameters go to the driver apart from the statement, in both.
    assert!(python.contains("cursor.execute(compiled.sql, list(compiled.parameters))"));
    assert!(java.contains("compiled.bind(statement)"));
    let run = read(&example().join("run.sh"));
    assert!(run.contains("app-python/portal.py") && run.contains("exec:java"));
    // The warehouse's driver is pinned, like the warehouse.
    let requirements = read(&example().join("app-python/requirements.txt"));
    assert!(requirements
        .lines()
        .any(|line| line.starts_with("presto-python-client==")));
}

/// Every `.java` file under `folder`.
fn collect(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                collect(&path, found);
            }
        } else if path
            .extension()
            .is_some_and(|extension| extension == "java")
        {
            found.push(path);
        }
    }
}
