//! The catalogue of a release, on the files a release wrote.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use pp_semantic_catalogue::{
    releases, AssetKind, Error, Generated, Node, Reference, ReferenceKind, Release, CHAIN,
};
use pp_semantic_release::{
    assets_digest, build_checked, publish, AssetFile, Checks, Directory, Repository,
};
use serde_json::{json, Value};

const LINE: &str = "property/claims";

/// A directory of its own for one test, removed when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "ppcube-catalogue-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }

    fn repository(&self) -> Directory {
        Directory::new(&self.0)
    }

    fn path(&self, key: &str) -> PathBuf {
        self.0.join(key)
    }

    fn read(&self, key: &str) -> String {
        std::fs::read_to_string(self.path(key)).unwrap()
    }

    fn write(&self, key: &str, text: &str) {
        let path = self.path(key);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn remove(&self, key: &str) {
        std::fs::remove_file(self.path(key)).unwrap();
    }

    /// Publishes `files` as `LINE/version`, with a report of their data
    /// checks when one is given.
    fn release(&self, version: &str, files: &[AssetFile], report: Option<&str>) {
        let release = build_checked(
            version,
            files,
            &Checks {
                report,
                required: false,
            },
        )
        .unwrap_or_else(|error| panic!("{error}"));
        publish(&self.repository(), LINE, &release).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The example assets of the meta-model, as files under `assets`: seven
/// dimensions, five datasets, one view, eleven business metrics, thirteen
/// technical metrics and one baseline.
fn examples() -> Vec<AssetFile> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../pp-semantic-model/tests/assets");
    let mut files = Vec::new();
    for kind in [
        "dimensions",
        "datasets",
        "views",
        "metrics",
        "technical-metrics",
        "baselines",
    ] {
        let mut entries: Vec<_> = std::fs::read_dir(root.join(kind))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        entries.sort();
        for entry in entries {
            files.push(AssetFile {
                path: format!("{kind}/{}", entry.file_name().unwrap().to_string_lossy()),
                text: std::fs::read_to_string(&entry).unwrap(),
            });
        }
    }
    files
}

/// A report of the data checks of `assets`, as the data checks write one:
/// two checks of a dataset, one of a technical metric, one that did not run.
fn report(assets: &[AssetFile]) -> String {
    let checks = [
        json!({
            "id": "grain:claim_payments",
            "kind": "unique_grain",
            "asset": "datasets/claim_payments",
            "about": "payment_id",
            "data_sources": ["warehouse"],
            "outcome": "passed",
            "detail": "every value of payment_id is unique",
        }),
        json!({
            "id": "join:claim_payments.claims",
            "kind": "join_keys",
            "asset": "datasets/claim_payments",
            "about": "claim_id",
            "data_sources": ["warehouse"],
            "outcome": "passed",
            "detail": "every claim_id is in claims",
        }),
        json!({
            "id": "baseline:tm_indemnity_severity",
            "kind": "baseline",
            "asset": "technical-metrics/tm_indemnity_severity",
            "about": "finance_monthly_2026",
            "period": { "from": "2026-01-01", "to": "2026-03-31" },
            "data_sources": ["warehouse"],
            "outcome": "failed",
            "detail": "the value for MOTOR is 1.2% above the baseline",
        }),
        json!({
            "id": "dry_run:tm_paid_total",
            "kind": "dry_run",
            "asset": "technical-metrics/tm_paid_total",
            "about": "paid_total",
            "data_sources": ["warehouse"],
            "outcome": "not_run",
            "detail": "no connection",
        }),
    ];
    format!(
        "{:#}\n",
        json!({
            "schema": 1,
            "assets": assets_digest(assets),
            "period": { "from": "2026-01-01", "to": "2026-03-31" },
            "passed": 2,
            "failed": 1,
            "not_run": 1,
            "checks": checks,
        })
    )
}

fn asset(kind: AssetKind, id: &str) -> Node {
    Node::Asset {
        kind,
        id: id.to_owned(),
    }
}

fn table(table: &str) -> Node {
    Node::Table {
        data_source: "warehouse".to_owned(),
        table: table.to_owned(),
    }
}

fn reference(from: Node, to: Node, how: ReferenceKind) -> Reference {
    Reference { from, to, how }
}

// scenario: P2-CAT-001
#[test]
fn the_objects_of_a_release_are_its_assets_by_kind_in_the_order_of_the_chain() {
    let scratch = Scratch::new();
    scratch.release("v1", &examples(), None);
    let release = Release::open(&scratch.repository(), LINE, "v1").unwrap();

    let objects = release.objects(None);
    assert_eq!(objects.len(), 38);
    let ids = |kind: AssetKind| -> Vec<&str> {
        objects
            .iter()
            .filter(|object| object.kind == kind)
            .map(|object| object.id.as_str())
            .collect()
    };
    assert_eq!(
        ids(AssetKind::Dimension),
        [
            "accounting_date",
            "country",
            "line_of_business",
            "payment_type",
            "policy",
            "region",
            "report_date"
        ]
    );
    assert_eq!(
        ids(AssetKind::Dataset),
        [
            "claim_payments",
            "claim_reserves",
            "claims",
            "policies",
            "products"
        ]
    );
    assert_eq!(ids(AssetKind::View), ["claims_overview"]);
    assert_eq!(
        ids(AssetKind::BusinessMetric),
        [
            "expense_share",
            "expenses_per_claim",
            "expenses_prior_year",
            "indemnity_severity",
            "indemnity_severity_prior_year",
            "paid_growth_annual",
            "paid_net_of_expenses",
            "paid_per_claim",
            "paid_total",
            "paid_trailing_year",
            "paid_year_to_date"
        ]
    );
    assert_eq!(
        ids(AssetKind::TechnicalMetric),
        [
            "tm_expense_share",
            "tm_expenses_per_claim",
            "tm_expenses_prior_year",
            "tm_indemnity_severity",
            "tm_indemnity_severity_known_cause",
            "tm_indemnity_severity_prior_year",
            "tm_paid_growth_annual",
            "tm_paid_net_of_expenses",
            "tm_paid_per_claim",
            "tm_paid_total",
            "tm_paid_total_fast",
            "tm_paid_trailing_year",
            "tm_paid_year_to_date"
        ]
    );
    assert_eq!(ids(AssetKind::Baseline), ["finance_monthly_2026"]);
    // The kinds come in the order of the chain, each kind gathered.
    let mut kinds: Vec<AssetKind> = objects.iter().map(|object| object.kind).collect();
    kinds.dedup();
    assert_eq!(kinds, CHAIN);

    let object = |kind: AssetKind, id: &str| {
        objects
            .iter()
            .find(|object| object.kind == kind && object.id == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    let dimension = object(AssetKind::Dimension, "line_of_business");
    assert_eq!(
        (
            dimension.version,
            dimension.name.as_deref(),
            dimension.owner.as_deref()
        ),
        (1, Some("Line of business"), Some("product-office"))
    );
    assert_eq!(dimension.generates, Generated::None);

    // A dataset generates the cube named after it.
    let dataset = object(AssetKind::Dataset, "claim_payments");
    assert_eq!(
        (
            dataset.version,
            dataset.name.as_deref(),
            dataset.owner.as_deref()
        ),
        (3, Some("Claim payments"), Some("claims-data"))
    );
    assert_eq!(
        dataset.generates,
        Generated::Cube {
            name: "claim_payments".to_owned(),
            file: "property/claims/models/v1/cubes/claim_payments.yml".to_owned(),
        }
    );
    for dataset in objects
        .iter()
        .filter(|object| object.kind == AssetKind::Dataset)
    {
        assert!(
            matches!(&dataset.generates, Generated::Cube { name, .. } if name == &dataset.id),
            "{}",
            dataset.id
        );
    }

    // An analysis view generates the Cube view named after it.
    let view = object(AssetKind::View, "claims_overview");
    assert_eq!(
        (view.version, view.name.as_deref(), view.owner.as_deref()),
        (2, Some("Claims overview"), Some("claims-data"))
    );
    assert_eq!(
        view.generates,
        Generated::View {
            name: "claims_overview".to_owned(),
            file: "property/claims/models/v1/views/claims_overview.yml".to_owned(),
        }
    );

    let metric = object(AssetKind::BusinessMetric, "paid_total");
    assert_eq!(
        (
            metric.version,
            metric.name.as_deref(),
            metric.owner.as_deref()
        ),
        (1, Some("Paid"), Some("claims-analytics"))
    );
    assert_eq!(metric.generates, Generated::None);

    // A technical metric generates the measure the binding file names, on
    // the view; it has a label where it has a name.
    let technical = object(AssetKind::TechnicalMetric, "tm_paid_total");
    assert_eq!(
        (
            technical.version,
            technical.name.as_deref(),
            technical.owner.as_deref()
        ),
        (1, None, None)
    );
    assert_eq!(
        technical.generates,
        Generated::Measure {
            name: "claims_overview.tm_paid_total".to_owned(),
            file: "property/claims/models/v1/views/claims_overview.yml".to_owned(),
        }
    );
    let labelled = object(AssetKind::TechnicalMetric, "tm_indemnity_severity");
    assert_eq!(
        (labelled.name.as_deref(), labelled.owner.as_deref()),
        (
            Some("Indemnity severity, from payments"),
            Some("claims-data")
        )
    );

    let baseline = object(AssetKind::Baseline, "finance_monthly_2026");
    assert_eq!(
        (baseline.name.as_deref(), baseline.owner.as_deref()),
        (None, None)
    );
    assert_eq!(baseline.generates, Generated::None);

    // Of one kind: the assets of that kind alone, in the same order.
    let datasets = release.objects(Some(AssetKind::Dataset));
    assert_eq!(datasets.len(), 5);
    assert_eq!(
        datasets,
        objects
            .iter()
            .filter(|object| object.kind == AssetKind::Dataset)
            .cloned()
            .collect::<Vec<_>>()
    );
    assert_eq!(
        release.objects(Some(AssetKind::Baseline)),
        vec![baseline.clone()]
    );
}

// scenario: P2-CAT-002
#[test]
fn the_page_of_an_object_holds_the_file_the_document_and_what_is_derived() {
    let assets = examples();
    let scratch = Scratch::new();
    scratch.release("v1", &assets, Some(&report(&assets)));
    scratch.release("v2", &assets, None);
    let repository = scratch.repository();
    let with = Release::open(&repository, LINE, "v1").unwrap();
    let without = Release::open(&repository, LINE, "v2").unwrap();
    let released = |kind: &str, id: &str| {
        assets
            .iter()
            .find(|file| file.path == format!("{kind}/{id}.yaml"))
            .unwrap()
            .text
            .as_str()
    };
    let record: Value = serde_json::from_str(
        &repository
            .read(&format!("{LINE}/releases/v1/release.json"))
            .unwrap(),
    )
    .unwrap();
    let stated = |kind: &str, id: &str| {
        record["assets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["kind"] == kind && entry["id"] == id)
            .unwrap()["digest"]
            .clone()
    };
    // The file as released, byte for byte, and the same document as JSON.
    let page = |release: &Release, kind: AssetKind, id: &str| {
        let object = release.object(kind, id).unwrap_or_else(|| panic!("{id}"));
        let text = released(kind.directory(), id);
        assert_eq!(object.definition_text, text);
        assert_eq!(object.digest, stated(kind.directory(), id));
        let document: serde_norway::Value = serde_norway::from_str(text).unwrap();
        assert_eq!(
            object.definition_json,
            serde_json::to_value(document).unwrap(),
            "{id}"
        );
        assert_eq!(
            object.file,
            format!("{LINE}/releases/v1/assets/{}/{id}.yaml", kind.directory())
        );
        object
    };
    let array = |value: &Value| value.as_array().unwrap().clone();
    let named = |value: &Value, name: &str| {
        array(value)
            .into_iter()
            .find(|entry| entry["name"] == name)
            .unwrap_or_else(|| panic!("{name}"))
    };

    // A dataset: per field the dimension it stands for and the column it
    // reads; per measure the field it aggregates; its joins and filters.
    let dataset = page(&with, AssetKind::Dataset, "claim_payments");
    assert_eq!(dataset.facts["grain"], json!(["payment_id"]));
    let fields = &dataset.facts["fields"];
    assert_eq!(named(fields, "payment_type")["dimension"], "payment_type");
    assert_eq!(
        named(fields, "payment_type")["columns"],
        json!(["payment_type"])
    );
    assert_eq!(named(fields, "payment_type")["type"], "string");
    assert_eq!(named(fields, "paid_at")["dimension"], "accounting_date");
    assert_eq!(named(fields, "paid_at")["type"], "time");
    assert_eq!(named(fields, "paid_amount")["dimension"], Value::Null);
    assert_eq!(
        named(fields, "paid_amount")["columns"],
        json!(["paid_amount"])
    );
    // An expression names its columns as `{CUBE}.column`.
    assert_eq!(named(fields, "payee_id")["columns"], json!(["payee_id"]));
    let measures = &dataset.facts["measures"];
    assert_eq!(named(measures, "paid_total")["agg"], "sum");
    assert_eq!(named(measures, "paid_total")["field"], "paid_amount");
    assert_eq!(named(measures, "paid_total")["additivity"], "additive");
    assert_eq!(named(measures, "payment_count")["field"], Value::Null);
    assert_eq!(
        named(measures, "indemnity_paid")["filters"],
        json!([{ "field": "payment_type", "operator": "equals", "values": ["INDEMNITY"] }])
    );
    assert_eq!(
        dataset.facts["joins"],
        json!([{
            "to": "claims",
            "relationship": "many_to_one",
            "on": [{ "field": "claim_id", "to_field": "claim_id" }],
        }])
    );
    assert_eq!(
        dataset.facts["mandatory_filters"],
        json!([
            { "field": "is_reversed", "operator": "equals", "values": ["false"] },
            { "field": "paid_at", "operator": "set", "values": [] },
        ])
    );
    assert_eq!(
        dataset.facts["limits"],
        json!({ "max_rows": 50000, "time_range_required": true })
    );

    // A view: every member with its path, its dataset and the dimension a
    // field stands for; and the dimensions of the release it does not reach.
    let view = page(&with, AssetKind::View, "claims_overview");
    assert_eq!(view.facts["root"], "claim_payments");
    let members = &view.facts["members"];
    let measure = named(&members["measures"], "claim_count");
    assert_eq!(measure["path"], "claim_payments.claims");
    assert_eq!(measure["dataset"], "claims");
    let field = named(&members["fields"], "reported_at");
    assert_eq!(field["path"], "claim_payments.claims");
    assert_eq!(field["dataset"], "claims");
    // The view says which dimension this field stands for in it.
    assert_eq!(field["dimension"], "report_date");
    let field = named(&members["fields"], "line_of_business");
    assert_eq!(field["path"], "claim_payments.claims.policies.products");
    assert_eq!(field["dataset"], "products");
    assert_eq!(field["dimension"], "line_of_business");
    let field = named(&members["fields"], "cause_cd");
    assert_eq!(field["dimension"], Value::Null);
    assert_eq!(array(&members["measures"]).len(), 4);
    assert_eq!(array(&members["fields"]).len(), 6);
    assert_eq!(
        view.facts["unreached_dimensions"],
        json!(["country", "policy"])
    );

    // A business metric: its implementations in the order they are tried.
    let metric = page(&with, AssetKind::BusinessMetric, "indemnity_severity");
    assert_eq!(metric.facts["id"], "indemnity_severity");
    assert_eq!(metric.facts["name"], "Indemnity severity");
    let implementations = array(&metric.facts["implementations"]);
    let tried: Vec<&str> = implementations
        .iter()
        .map(|implementation| implementation["technical_metric"].as_str().unwrap())
        .collect();
    assert_eq!(
        tried,
        ["tm_indemnity_severity", "tm_indemnity_severity_known_cause"]
    );
    // The binding file's entry for the metric: the profile as grain,
    // freshness and exactness, the coverage as its bounds, the dimensions,
    // what each computes and in what it differs from the primary.
    for implementation in &implementations {
        for key in [
            "grain",
            "freshness",
            "exactness",
            "role",
            "priority",
            "from",
            "dimensions",
            "definition",
            "member",
        ] {
            assert!(!implementation[key].is_null(), "{key}: {implementation}");
        }
        assert!(implementation
            .get("differences")
            .is_none_or(|differences| !differences.as_array().unwrap().is_empty()));
    }
    assert_eq!(implementations[0]["role"], "primary");
    assert_eq!(implementations[0].get("differences"), None);
    assert_eq!(implementations[1]["role"], "alternative");
    assert!(!array(&implementations[1]["differences"]).is_empty());
    assert_eq!(
        implementations[1]["deviation"],
        "Counts only the claims that have a recorded cause."
    );

    // A technical metric: what it computes, in what it differs from the
    // primary implementation, and the measure it generates.
    let primary = page(&with, AssetKind::TechnicalMetric, "tm_indemnity_severity");
    // What it computes, said without its own names, counted by the dimension
    // its time member stands for.
    let definition = primary.facts["effective_definition"].as_str().unwrap();
    assert_eq!(
        definition,
        "sum(claim_payments.paid_amount)[payment_type equals INDEMNITY] / count(claims) by accounting_date"
    );
    assert_eq!(primary.facts["differences"], json!([]));
    assert_eq!(
        primary.facts["member"],
        "claims_overview.tm_indemnity_severity"
    );
    assert_eq!(primary.facts["calculation"], "ratio");
    assert_eq!(
        primary.facts["baseline"],
        json!({ "source": "finance_monthly_2026", "tolerance": 0.005 })
    );
    let alternative = page(
        &with,
        AssetKind::TechnicalMetric,
        "tm_indemnity_severity_known_cause",
    );
    assert!(!array(&alternative.facts["differences"]).is_empty());
    assert_eq!(
        alternative.facts["member"],
        "claims_overview.tm_indemnity_severity_known_cause"
    );

    // A baseline: the technical metrics reconciled with it.
    let baseline = page(&with, AssetKind::Baseline, "finance_monthly_2026");
    assert_eq!(baseline.facts["metric"], "indemnity_severity");
    assert_eq!(array(&baseline.facts["rows"]).len(), 3);
    assert_eq!(
        baseline.facts["rows"][0],
        json!({
            "period": { "from": "2026-01-01", "to": "2026-03-31" },
            "where": { "line_of_business": "MOTOR" },
            "value": 2250.0,
        })
    );
    assert_eq!(
        baseline.facts["reconciled_by"],
        json!(["tm_indemnity_severity"])
    );

    // A dimension: nothing beyond its document.
    let dimension = page(&with, AssetKind::Dimension, "region");
    assert_eq!(dimension.facts, json!({}));

    // The report's entries about the object, and none where no report was kept.
    let ids = |object: &pp_semantic_catalogue::Object| -> Vec<String> {
        array(object.checks.as_ref().unwrap())
            .iter()
            .map(|entry| entry["id"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        ids(&dataset),
        ["grain:claim_payments", "join:claim_payments.claims"]
    );
    assert_eq!(
        ids(&primary),
        ["baseline:tm_indemnity_severity"],
        "the entries about this technical metric"
    );
    assert_eq!(ids(&dimension), Vec::<String>::new());
    for (kind, id) in [
        (AssetKind::Dataset, "claim_payments"),
        (AssetKind::View, "claims_overview"),
        (AssetKind::BusinessMetric, "indemnity_severity"),
        (AssetKind::TechnicalMetric, "tm_indemnity_severity"),
        (AssetKind::Dimension, "region"),
        (AssetKind::Baseline, "finance_monthly_2026"),
    ] {
        let object = without.object(kind, id).unwrap();
        assert!(object.checks.is_none(), "{id}");
        assert_eq!(
            object.definition_text,
            with.object(kind, id).unwrap().definition_text
        );
    }
}

// scenario: P2-CAT-003
#[test]
fn the_generated_model_is_the_files_the_release_wrote() {
    let scratch = Scratch::new();
    scratch.release("v1", &examples(), None);
    let repository = scratch.repository();
    let release = Release::open(&repository, LINE, "v1").unwrap();
    let read = |key: &str| repository.read(&format!("{LINE}/{key}")).unwrap();
    let record: Value = serde_json::from_str(&read("releases/v1/release.json")).unwrap();
    let manifest: Value = serde_json::from_str(&read("models/v1/manifest.json")).unwrap();

    let generated = release.generated();
    assert_eq!(generated.digest, record["model"]["digest"]);
    assert_eq!(generated.digest, manifest["digest"]);
    let listed: Vec<(&str, &str, &str)> = generated
        .files
        .iter()
        .map(|file| (file.kind.as_str(), file.name.as_str(), file.path.as_str()))
        .collect();
    assert_eq!(
        listed,
        [
            (
                "cube",
                "claim_payments",
                "property/claims/models/v1/cubes/claim_payments.yml"
            ),
            (
                "cube",
                "claim_reserves",
                "property/claims/models/v1/cubes/claim_reserves.yml"
            ),
            (
                "cube",
                "claims",
                "property/claims/models/v1/cubes/claims.yml"
            ),
            (
                "cube",
                "policies",
                "property/claims/models/v1/cubes/policies.yml"
            ),
            (
                "cube",
                "products",
                "property/claims/models/v1/cubes/products.yml"
            ),
            (
                "view",
                "claims_overview",
                "property/claims/models/v1/views/claims_overview.yml"
            ),
            (
                "bindings",
                "bindings.json",
                "property/claims/releases/v1/bindings.json"
            ),
        ]
    );
    assert!(generated.files.iter().all(|file| file.text.is_none()));

    // One by name, with the text the release wrote.
    for (name, key) in [
        ("claim_payments", "models/v1/cubes/claim_payments.yml"),
        ("claims_overview", "models/v1/views/claims_overview.yml"),
        ("bindings.json", "releases/v1/bindings.json"),
    ] {
        let file = release
            .generated_file(name)
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(file.name, name);
        assert_eq!(file.path, format!("{LINE}/{key}"));
        assert_eq!(file.text.as_deref(), Some(read(key).as_str()));
    }

    // The cube is named after its dataset, the view after its analysis view.
    for object in release.objects(None) {
        let name = match &object.generates {
            Generated::Cube { name, .. } | Generated::View { name, .. } => name,
            _ => continue,
        };
        let kind = if object.kind == AssetKind::Dataset {
            "cube"
        } else {
            "view"
        };
        assert_eq!(&object.id, name);
        assert_eq!(release.generated_file(name).unwrap().kind, kind);
    }
}

// scenario: P2-CAT-004
#[test]
fn lineage_holds_what_refers_to_what() {
    let scratch = Scratch::new();
    scratch.release("v1", &examples(), None);
    let release = Release::open(&scratch.repository(), LINE, "v1").unwrap();
    let kind = |kind: AssetKind| move |id: &str| asset(kind, id);
    let dataset = kind(AssetKind::Dataset);
    let view = kind(AssetKind::View);
    let dimension = kind(AssetKind::Dimension);
    let technical = kind(AssetKind::TechnicalMetric);

    let lineage = release.lineage(None).unwrap();
    assert!(lineage.focus.is_none());
    // Every asset of the release and every table its datasets read.
    assert_eq!(lineage.nodes.len(), 38 + 5);
    for object in release.objects(None) {
        assert!(lineage.nodes.contains(&asset(object.kind, &object.id)));
    }
    for name in [
        "dw.ins_claim_payment",
        "dw.ins_claim_reserve",
        "dw.ins_claim",
        "dw.ins_policy",
        "dw.ins_product",
    ] {
        assert!(lineage.nodes.contains(&table(name)), "{name}");
    }
    let has = |from: Node, to: Node, how: ReferenceKind| {
        lineage.references.contains(&reference(from, to, how))
    };
    // A dataset to the table it reads, to a dimension a field stands for and
    // to a dataset it joins.
    assert!(has(
        dataset("claim_payments"),
        table("dw.ins_claim_payment"),
        ReferenceKind::ReadsTable
    ));
    assert!(has(
        dataset("claim_payments"),
        dimension("payment_type"),
        ReferenceKind::FieldStandsFor
    ));
    assert!(has(
        dataset("claim_payments"),
        dataset("claims"),
        ReferenceKind::Join
    ));
    // A view to the datasets it starts at or reaches, and to a dimension a
    // field stands for in it.
    assert!(has(
        view("claims_overview"),
        dataset("claim_payments"),
        ReferenceKind::ViewPath
    ));
    assert!(has(
        view("claims_overview"),
        dataset("products"),
        ReferenceKind::ViewPath
    ));
    assert!(has(
        view("claims_overview"),
        dimension("report_date"),
        ReferenceKind::ViewFieldStandsFor
    ));
    // A technical metric to the business metric it implements, to its view,
    // to a technical metric an input is, and to the baseline it is
    // reconciled with.
    assert!(has(
        technical("tm_paid_total"),
        asset(AssetKind::BusinessMetric, "paid_total"),
        ReferenceKind::Implements
    ));
    assert!(has(
        technical("tm_paid_total"),
        view("claims_overview"),
        ReferenceKind::DefinedOn
    ));
    assert!(has(
        technical("tm_paid_per_claim"),
        technical("tm_paid_total"),
        ReferenceKind::Input
    ));
    assert!(has(
        technical("tm_indemnity_severity"),
        asset(AssetKind::Baseline, "finance_monthly_2026"),
        ReferenceKind::ReconciledWith
    ));
    // A baseline to its business metric and to a dimension a row is sliced by.
    assert!(has(
        asset(AssetKind::Baseline, "finance_monthly_2026"),
        asset(AssetKind::BusinessMetric, "indemnity_severity"),
        ReferenceKind::ValuesOf
    ));
    assert!(has(
        asset(AssetKind::Baseline, "finance_monthly_2026"),
        dimension("line_of_business"),
        ReferenceKind::SlicedBy
    ));
    // A dimension to its parent.
    assert!(has(
        dimension("region"),
        dimension("country"),
        ReferenceKind::Parent
    ));
    // Without repeats, sorted.
    let mut sorted = lineage.references.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(lineage.references, sorted);
    assert_eq!(
        lineage
            .nodes
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        lineage.nodes.len()
    );

    // For a named object: its references, the references to it, and the
    // closures without the object itself.
    let focus = |kind: AssetKind, id: &str| {
        let lineage = release.lineage(Some((kind, id))).unwrap();
        assert_eq!(lineage.nodes, lineage.nodes);
        let focus = lineage.focus.unwrap();
        assert!(!focus.depends_on.contains(&asset(kind, id)));
        assert!(!focus.dependents.contains(&asset(kind, id)));
        let node = asset(kind, id);
        assert_eq!(
            focus.references,
            lineage
                .references
                .iter()
                .filter(|reference| reference.from == node)
                .cloned()
                .collect::<Vec<_>>()
        );
        assert_eq!(
            focus.referenced_by,
            lineage
                .references
                .iter()
                .filter(|reference| reference.to == node)
                .cloned()
                .collect::<Vec<_>>()
        );
        focus
    };
    let sorted = |mut nodes: Vec<Node>| {
        nodes.sort();
        nodes
    };
    let technical_ids: Vec<Node> = release
        .objects(Some(AssetKind::TechnicalMetric))
        .iter()
        .map(|object| asset(AssetKind::TechnicalMetric, &object.id))
        .collect();

    // A dataset: what it reads and stands for, what rests on it.
    let payments = focus(AssetKind::Dataset, "claim_payments");
    assert_eq!(
        sorted(
            payments
                .references
                .iter()
                .map(|reference| reference.to.clone())
                .collect()
        ),
        sorted(vec![
            dimension("accounting_date"),
            dimension("payment_type"),
            dataset("claims"),
            table("dw.ins_claim_payment"),
        ])
    );
    assert_eq!(
        payments.referenced_by,
        vec![reference(
            view("claims_overview"),
            dataset("claim_payments"),
            ReferenceKind::ViewPath
        )]
    );
    assert_eq!(
        sorted(payments.depends_on),
        sorted(vec![
            dimension("accounting_date"),
            dimension("payment_type"),
            dimension("policy"),
            dimension("region"),
            dimension("line_of_business"),
            dimension("country"),
            dataset("claims"),
            dataset("policies"),
            dataset("products"),
            table("dw.ins_claim_payment"),
            table("dw.ins_claim"),
            table("dw.ins_policy"),
            table("dw.ins_product"),
        ])
    );
    // What rests on it: the view that starts at it, and what is defined on
    // that view.
    let mut expected = vec![view("claims_overview")];
    expected.extend(technical_ids.iter().cloned());
    assert_eq!(sorted(payments.dependents), sorted(expected));

    // A dimension: what stands for it, and what rests on that.
    let payment_type = focus(AssetKind::Dimension, "payment_type");
    assert!(payment_type.references.is_empty());
    assert_eq!(
        payment_type.referenced_by,
        vec![
            reference(
                dataset("claim_payments"),
                dimension("payment_type"),
                ReferenceKind::FieldStandsFor
            ),
            reference(
                view("claims_overview"),
                dimension("payment_type"),
                ReferenceKind::ViewFieldStandsFor
            ),
        ]
    );
    assert!(payment_type.depends_on.is_empty());
    let mut expected = vec![dataset("claim_payments"), view("claims_overview")];
    expected.extend(technical_ids.iter().cloned());
    assert_eq!(sorted(payment_type.dependents), sorted(expected));

    // A technical metric: what it is built on, and what is built on it.
    let paid_total = focus(AssetKind::TechnicalMetric, "tm_paid_total");
    assert_eq!(
        sorted(
            paid_total
                .references
                .iter()
                .map(|reference| reference.to.clone())
                .collect()
        ),
        sorted(vec![
            asset(AssetKind::BusinessMetric, "paid_total"),
            view("claims_overview"),
        ])
    );
    assert_eq!(
        paid_total.referenced_by,
        vec![reference(
            technical("tm_paid_per_claim"),
            technical("tm_paid_total"),
            ReferenceKind::Input
        )]
    );
    assert_eq!(
        sorted(paid_total.depends_on),
        sorted(vec![
            asset(AssetKind::BusinessMetric, "paid_total"),
            view("claims_overview"),
            dataset("claim_payments"),
            dataset("claims"),
            dataset("policies"),
            dataset("products"),
            table("dw.ins_claim_payment"),
            table("dw.ins_claim"),
            table("dw.ins_policy"),
            table("dw.ins_product"),
            dimension("accounting_date"),
            dimension("payment_type"),
            dimension("policy"),
            dimension("region"),
            dimension("line_of_business"),
            dimension("report_date"),
            dimension("country"),
        ])
    );
    assert_eq!(paid_total.dependents, vec![technical("tm_paid_per_claim")]);

    // A business metric: what implements it, and what rests on that.
    let metric = focus(AssetKind::BusinessMetric, "paid_total");
    assert!(metric.references.is_empty());
    assert!(metric.depends_on.is_empty());
    assert_eq!(
        sorted(
            metric
                .referenced_by
                .iter()
                .map(|reference| reference.from.clone())
                .collect()
        ),
        sorted(vec![
            technical("tm_paid_total"),
            technical("tm_paid_total_fast")
        ])
    );
    assert_eq!(
        sorted(metric.dependents),
        sorted(vec![
            technical("tm_paid_total"),
            technical("tm_paid_total_fast"),
            technical("tm_paid_per_claim"),
        ])
    );

    // An object the release does not have has no lineage.
    assert!(release
        .lineage(Some((AssetKind::Dataset, "no_such")))
        .is_none());
}

// scenario: P2-CAT-005
#[test]
fn the_releases_of_a_line_are_the_versions_whose_record_and_manifest_are_there() {
    let assets = examples();
    let scratch = Scratch::new();
    scratch.release("2026-01", &assets, Some(&report(&assets)));
    scratch.release("2026-02", &assets, None);
    // A release that was interrupted before its model manifest was written.
    scratch.release("2026-03", &assets, None);
    scratch.remove(&format!("{LINE}/models/2026-03/manifest.json"));

    let listed = releases(&scratch.repository(), LINE).unwrap();
    assert_eq!(
        listed
            .iter()
            .map(|record| record.version.as_str())
            .collect::<Vec<_>>(),
        ["2026-01", "2026-02"]
    );
    let manifest: Value =
        serde_json::from_str(&scratch.read(&format!("{LINE}/models/2026-01/manifest.json")))
            .unwrap();
    for record in &listed {
        assert_eq!(record.model_digest, manifest["digest"]);
        assert_eq!(
            record.assets,
            vec![
                (AssetKind::Dimension, 7),
                (AssetKind::Dataset, 5),
                (AssetKind::View, 1),
                (AssetKind::BusinessMetric, 11),
                (AssetKind::TechnicalMetric, 13),
                (AssetKind::Baseline, 1),
            ]
        );
    }
    let checks = listed[0].checks.as_ref().unwrap();
    assert_eq!(
        (
            checks.passed,
            checks.failed,
            checks.not_run,
            checks.required
        ),
        (2, 1, 1, false)
    );
    assert_eq!(
        checks.period,
        json!({ "from": "2026-01-01", "to": "2026-03-31" })
    );
    assert!(listed[1].checks.is_none());

    // A line with no release is an empty list; a name that is not a business
    // line is refused as a name.
    assert_eq!(releases(&scratch.repository(), "other").unwrap(), vec![]);
    for line in ["Claims", "../claims", "property/claims/models", ""] {
        assert!(
            matches!(releases(&scratch.repository(), line), Err(Error::Name(_))),
            "{line:?}"
        );
    }
}

// scenario: P2-CAT-006
#[test]
fn a_release_is_opened_only_when_it_is_what_its_record_names() {
    let assets = examples();
    let scratch = Scratch::new();
    scratch.release("v1", &assets, Some(&report(&assets)));
    let repository = scratch.repository();
    let open = |version: &str| Release::open(&repository, LINE, version);
    open("v1").expect("the release as it was published");
    let released = |name: &str| format!("{LINE}/releases/v1/{name}");
    let model = |name: &str| format!("{LINE}/models/v1/{name}");

    let mut failures = vec![
        // It is not there.
        open("v0").unwrap_err(),
        // Its version is a path.
        open("../v1").unwrap_err(),
        open("models/v1").unwrap_err(),
        Release::open(&repository, "../property", "v1").unwrap_err(),
    ];
    // Its model manifest is missing: the release is not complete.
    let manifest = scratch.read(&model("manifest.json"));
    scratch.remove(&model("manifest.json"));
    failures.push(open("v1").unwrap_err());
    scratch.write(&model("manifest.json"), &manifest);
    // An asset file, the binding file or the report was changed after the
    // release.
    for key in [
        released("assets/dimensions/region.yaml"),
        released("bindings.json"),
        released("checks.json"),
    ] {
        let kept = scratch.read(&key);
        scratch.write(&key, &format!("{kept}\n"));
        failures.push(open("v1").unwrap_err());
        scratch.write(&key, &kept);
    }
    // A model file was changed after the release: the model is another one.
    let key = model("cubes/products.yml");
    let kept = scratch.read(&key);
    let changed = kept.replace("dw.ins_product", "dw.other_product");
    assert_ne!(changed, kept, "the file names its table");
    scratch.write(&key, &changed);
    failures.push(open("v1").unwrap_err());
    scratch.write(&key, &kept);
    open("v1").expect("as it was");

    // Every asset loads and is the one its record lists by digest, and the
    // assets do not pass the second tier together.
    let record: Value = serde_json::from_str(&scratch.read(&released("release.json"))).unwrap();
    let mut without = record.clone();
    without["assets"] = Value::Array(
        record["assets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|entry| !(entry["kind"] == "dimensions" && entry["id"] == "line_of_business"))
            .cloned()
            .collect(),
    );
    scratch.write(&released("release.json"), &format!("{without:#}\n"));
    scratch.remove(&released("assets/dimensions/line_of_business.yaml"));
    let error = open("v1").unwrap_err();
    assert!(error.to_string().contains("second tier"), "{error}");
    failures.push(error);

    // Each is a failure of the release, and none carries a key of the
    // repository or anything a storage wrote.
    for failure in &failures {
        assert!(matches!(failure, Error::Release(_)), "{failure}");
        let message = failure.to_string();
        assert!(
            !message.contains(scratch.0.to_string_lossy().as_ref()),
            "{message}"
        );
        assert!(!message.contains("releases/v1"), "{message}");
        assert!(!message.contains("No such file"), "{message}");
        assert!(!message.contains("os error"), "{message}");
    }
}

// scenario: P2-CAT-007
#[test]
fn what_a_release_does_not_have_is_not_found() {
    let scratch = Scratch::new();
    scratch.release("v1", &examples(), None);
    let repository = scratch.repository();
    let release = Release::open(&repository, LINE, "v1").unwrap();

    assert!(release.object(AssetKind::Dataset, "no_such").is_none());
    // The id of an asset of another kind.
    assert!(release
        .object(AssetKind::BusinessMetric, "claim_payments")
        .is_none());
    assert!(!release.has(AssetKind::Dimension, "no_such"));
    assert!(release.generated_file("no_such").is_none());
    assert!(release
        .lineage(Some((AssetKind::Dimension, "no_such")))
        .is_none());

    // A release that is not there is a failure of the release.
    let error = Release::open(&repository, LINE, "v0").unwrap_err();
    assert!(matches!(error, Error::Release(_)), "{error}");
}
