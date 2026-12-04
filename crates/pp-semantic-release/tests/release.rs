//! A release, from asset files to a version the compile service offers.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use pp_cube_compile::{CompileContext, DialectId};
use pp_cube_model::{assemble, load_query, ModelFile};
use pp_cube_service::store::{DirectoryStore, StoreSync};
use pp_cube_service::CubeService;
use pp_semantic_release::{
    build, publish, read_assets, AssetFile, Directory, Release, ReleaseError, Repository,
};
use sha2::{Digest, Sha256};

const LINE: &str = "property/claims";

/// A directory of its own for one test, removed when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "ppcube-release-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }

    /// With the example assets of the meta-model as the assets of `LINE`.
    fn with_assets() -> Self {
        let scratch = Self::new();
        for file in examples() {
            scratch.write(&format!("{LINE}/assets/{}", file.path), &file.text);
        }
        scratch
    }

    fn write(&self, key: &str, text: &str) {
        let path = self.0.join(key);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn repository(&self) -> Directory {
        Directory::new(&self.0)
    }

    /// Every file, by its key.
    fn keys(&self) -> Vec<String> {
        self.repository().list("").unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The example assets of the meta-model, as files under `assets`.
fn examples() -> Vec<AssetFile> {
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

fn sha256(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold("sha256:".to_owned(), |mut hex, byte| {
            hex.push_str(&format!("{byte:02x}"));
            hex
        })
}

/// What the compile service finds in a store.
fn scanned(root: &Path) -> (CubeService, pp_cube_service::store::Scan) {
    let service = CubeService::new([("warehouse".to_owned(), DialectId::Presto)]);
    let scan = StoreSync::new(DirectoryStore::new(root))
        .scan(&service)
        .unwrap();
    (service, scan)
}

// scenario: P1-REL-001
#[test]
fn a_release_is_a_function_of_the_asset_files() {
    let assets = examples();
    let release = build("2026-12", &assets).unwrap();
    let mut reversed = assets.clone();
    reversed.reverse();
    assert_eq!(
        build("2026-12", &reversed).unwrap(),
        release,
        "whatever the order"
    );

    let paths: Vec<&str> = release.files.keys().map(String::as_str).collect();
    let under = |prefix: &str| paths.iter().filter(|path| path.starts_with(prefix)).count();
    assert_eq!(under("models/2026-12/cubes/"), 5);
    assert_eq!(under("models/2026-12/views/"), 1);
    assert_eq!(under("releases/2026-12/assets/"), assets.len());
    assert_eq!(paths.len(), 5 + 1 + assets.len() + 2, "{paths:#?}");
    assert_eq!(release.manifest.0, "models/2026-12/manifest.json");
    assert!(
        !release.files.contains_key(&release.manifest.0),
        "the manifest is apart: it is written last"
    );

    // The model's files are a model directory as the kernel assembles one,
    // and the manifest states the digest of exactly that model.
    let model: Vec<ModelFile<'_>> = release
        .files
        .iter()
        .filter_map(|(path, text)| {
            Some(ModelFile {
                path: path.strip_prefix("models/2026-12/")?,
                text,
            })
        })
        .collect();
    let model = assemble(&model).unwrap();
    assert_eq!(
        pp_cube_compile::model_digest(&model).unwrap(),
        release.model_digest
    );
    let manifest: serde_json::Value = serde_json::from_str(&release.manifest.1).unwrap();
    assert_eq!(
        manifest,
        serde_json::json!({ "schema": 1, "digest": release.model_digest })
    );

    // The definitions are kept as they were read, and the record names each by digest.
    let record: serde_json::Value =
        serde_json::from_str(&release.files["releases/2026-12/release.json"]).unwrap();
    assert_eq!(record["schema"], 1);
    assert_eq!(record["version"], "2026-12");
    assert_eq!(
        record["model"],
        serde_json::json!({ "path": "models/2026-12", "digest": release.model_digest })
    );
    assert_eq!(
        record["bindings"]["digest"],
        sha256(&release.files["releases/2026-12/bindings.json"])
    );
    let recorded = record["assets"].as_array().unwrap();
    assert_eq!(recorded.len(), assets.len());
    for file in &assets {
        let kept = &release.files[&format!("releases/2026-12/assets/{}", file.path)];
        assert_eq!(kept, &file.text);
        let (kind, name) = file.path.split_once('/').unwrap();
        let entry = recorded
            .iter()
            .find(|entry| entry["kind"] == kind && entry["id"] == name.trim_end_matches(".yaml"))
            .unwrap_or_else(|| panic!("{}", file.path));
        assert_eq!(entry["digest"], sha256(&file.text));
        assert!(entry["version"].as_u64().unwrap() >= 1);
    }
    let bindings: serde_json::Value =
        serde_json::from_str(&release.files["releases/2026-12/bindings.json"]).unwrap();
    assert_eq!(
        bindings["metrics"]["paid_total"]["implementations"][0]["member"],
        "claims_overview.tm_paid_total"
    );

    // Another version of the same assets differs in its paths and its name only.
    let other = build("2027-01", &assets).unwrap();
    assert_eq!(other.model_digest, release.model_digest);
    insta::assert_snapshot!(
        "release_record",
        release.files["releases/2026-12/release.json"]
    );
}

// scenario: P1-REL-002
#[test]
fn the_compile_service_offers_a_published_release_and_compiles_its_metrics() {
    let scratch = Scratch::with_assets();
    let repository = scratch.repository();
    let assets = read_assets(&repository, LINE).unwrap();
    let mut expected = examples();
    expected.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(
        assets, expected,
        "read as they are, in the order of their keys"
    );
    let release = build("2026-12", &assets).unwrap();
    publish(&repository, LINE, &release).unwrap();

    // The service reads the same directory. What lies beside `models` is not its.
    let (service, scan) = scanned(&scratch.0);
    assert_eq!(scan.loaded, ["property/claims/2026-12"]);
    assert_eq!(
        scan.rejected,
        [],
        "the assets and the release record do not disturb the store"
    );
    assert_eq!(
        service.versions(),
        [(
            "property/claims/2026-12".to_owned(),
            release.model_digest.clone()
        )]
    );

    let query = load_query(
        r#"{"measures":["claims_overview.tm_indemnity_severity"],"dimensions":["claims_overview.line_of_business"]}"#,
    )
    .unwrap();
    let context = CompileContext {
        request_id: String::new(),
        dialect: DialectId::Presto,
        timezone: "UTC".into(),
        security_filters: Vec::new(),
    };
    let compiled = service
        .compile("property/claims/2026-12", &query, &context)
        .unwrap();
    assert!(compiled.sql.contains("'INDEMNITY'"), "{}", compiled.sql);
    assert!(
        compiled
            .sql
            .contains("WHERE is_reversed = FALSE AND paid_at IS NOT NULL)"),
        "{}",
        compiled.sql
    );

    // A second release beside the first: both are offered.
    publish(&repository, LINE, &build("2027-01", &assets).unwrap()).unwrap();
    let (_, scan) = scanned(&scratch.0);
    assert_eq!(
        scan.loaded,
        ["property/claims/2026-12", "property/claims/2027-01"]
    );
    assert_eq!(scan.rejected, []);
}

// scenario: P1-REL-003
#[test]
fn a_version_is_written_once() {
    let scratch = Scratch::with_assets();
    let repository = scratch.repository();
    let release = build("v1", &read_assets(&repository, LINE).unwrap()).unwrap();
    publish(&repository, LINE, &release).unwrap();
    let written = scratch.keys();
    let content = |keys: &[String]| -> Vec<String> {
        keys.iter()
            .map(|key| repository.read(key).unwrap())
            .collect()
    };
    let before = content(&written);

    // Again, also with other content under the same name.
    scratch.write(
        &format!("{LINE}/assets/metrics/another.yaml"),
        "id: another\nversion: 1\nname: Another\ndefinition: Another one.\nowner: someone\n",
    );
    let changed = build("v1", &read_assets(&repository, LINE).unwrap()).unwrap();
    for attempt in [&release, &changed] {
        let error = publish(&repository, LINE, attempt).unwrap_err();
        assert!(matches!(error, ReleaseError::Exists(_)), "{error}");
        assert!(error.to_string().contains("a release is never replaced"));
    }
    let after: Vec<String> = scratch
        .keys()
        .into_iter()
        .filter(|key| !key.ends_with("another.yaml"))
        .collect();
    assert_eq!(after, written, "nothing was added");
    assert_eq!(content(&after), before, "nothing was changed");

    // A version half there, of either part, is not written into.
    for part in ["models", "releases"] {
        let half = Scratch::with_assets();
        half.write(&format!("{LINE}/{part}/v1/left-over"), "x");
        let keys = half.keys();
        let error = publish(&half.repository(), LINE, &release).unwrap_err();
        assert!(matches!(error, ReleaseError::Exists(_)), "{part}: {error}");
        assert_eq!(half.keys(), keys, "{part}");
    }
}

/// A repository that records what is created, and fails at one key.
struct Recording<'a> {
    inner: &'a Directory,
    created: RefCell<Vec<String>>,
    fail_at: Option<&'a str>,
}

impl Repository for Recording<'_> {
    fn list(&self, prefix: &str) -> std::io::Result<Vec<String>> {
        self.inner.list(prefix)
    }
    fn read(&self, key: &str) -> std::io::Result<String> {
        self.inner.read(key)
    }
    fn create(&self, key: &str, text: &str) -> std::io::Result<()> {
        if self.fail_at.is_some_and(|part| key.contains(part)) {
            return Err(std::io::Error::other("the storage went away"));
        }
        self.created.borrow_mut().push(key.to_owned());
        self.inner.create(key, text)
    }
}

// scenario: P1-REL-004
#[test]
fn the_manifest_is_written_last_and_an_interrupted_release_is_not_offered() {
    let scratch = Scratch::with_assets();
    let directory = scratch.repository();
    let release: Release = build("v1", &read_assets(&directory, LINE).unwrap()).unwrap();

    let recording = Recording {
        inner: &directory,
        created: RefCell::default(),
        fail_at: None,
    };
    publish(&recording, LINE, &release).unwrap();
    let created = recording.created.into_inner();
    assert_eq!(created.len(), release.files.len() + 1);
    assert_eq!(
        created.last().unwrap(),
        &format!("{LINE}/models/v1/manifest.json")
    );
    let first_of_model = created
        .iter()
        .position(|key| key.contains("/models/"))
        .unwrap();
    assert!(
        created[..first_of_model]
            .iter()
            .all(|key| key.contains("/releases/v1/")),
        "what was released is recorded before the model appears"
    );
    assert_eq!(
        first_of_model,
        created
            .iter()
            .filter(|key| key.contains("/releases/"))
            .count()
    );

    // Interrupted in the middle of the model: files are there, the manifest is not.
    let broken = Scratch::with_assets();
    let directory = broken.repository();
    let recording = Recording {
        inner: &directory,
        created: RefCell::default(),
        fail_at: Some("views/claims_overview.yml"),
    };
    let error = publish(&recording, LINE, &release).unwrap_err();
    assert!(matches!(error, ReleaseError::Storage(_)), "{error}");
    assert!(
        !error.to_string().contains("went away"),
        "the storage's own text is not passed on: {error}"
    );
    assert!(broken
        .keys()
        .iter()
        .any(|key| key.contains("/models/v1/cubes/")));
    assert!(!broken
        .keys()
        .iter()
        .any(|key| key.ends_with("manifest.json")));
    let (service, scan) = scanned(&broken.0);
    assert_eq!(
        (scan.loaded.len(), service.versions().len()),
        (0, 0),
        "{scan:?}"
    );
    // And the name is taken: the half-written version is not written over.
    assert!(matches!(
        publish(&directory, LINE, &release),
        Err(ReleaseError::Exists(_))
    ));
}

// scenario: P1-REL-005
#[test]
fn what_is_not_a_release_is_refused_and_nothing_is_written() {
    let assets = examples();
    let with = |change: &dyn Fn(&mut Vec<AssetFile>)| {
        let mut changed = assets.clone();
        change(&mut changed);
        build("v1", &changed).unwrap_err()
    };

    // Names.
    for version in ["", "-v1", "v 1", "v/1", "../v1", &"v".repeat(65)] {
        assert!(
            matches!(build(version, &assets), Err(ReleaseError::Name(_))),
            "{version:?}"
        );
    }
    let scratch = Scratch::with_assets();
    let repository = scratch.repository();
    let release = build("v1", &assets).unwrap();
    for line in [
        "",
        "Property",
        "a/b/c/d",
        "property/models",
        "assets",
        "property//claims",
        "../x",
    ] {
        assert!(
            matches!(read_assets(&repository, line), Err(ReleaseError::Name(_))),
            "{line:?}"
        );
        assert!(
            matches!(
                publish(&repository, line, &release),
                Err(ReleaseError::Name(_))
            ),
            "{line:?}"
        );
    }

    // Where a file is.
    let file = |path: &str| AssetFile {
        path: path.to_owned(),
        text: "id: x\n".to_owned(),
    };
    let ReleaseError::Layout(faults) = with(&|files| {
        files.extend([
            file("notes.md"),
            file("cubes/x.yaml"),
            file("metrics/x.yml"),
            file("metrics/sub/x.yaml"),
            file("metrics/.yaml"),
        ]);
    }) else {
        panic!()
    };
    assert_eq!(faults.len(), 5, "{faults:#?}");
    assert!(
        faults[0].contains("`cubes/x.yaml` is not `<kind>/<id>.yaml`"),
        "{}",
        faults[0]
    );
    assert!(
        matches!(build("v1", &[]), Err(ReleaseError::Layout(_))),
        "no asset at all"
    );

    // What a file holds: every issue of every file, with its file.
    let ReleaseError::Documents(issues) = with(&|files| {
        files[0].text.push_str("colour: blue\n");
        files[1].text = "id: [unclosed".to_owned();
        let renamed = files
            .iter_mut()
            .find(|file| file.path == "metrics/paid_total.yaml")
            .unwrap();
        renamed.path = "metrics/paid.yaml".to_owned();
    }) else {
        panic!()
    };
    let found: Vec<(&str, &str)> = issues
        .iter()
        .map(|(file, issue)| (file.as_str(), issue.rule.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            ("dimensions/accounting_date.yaml", "unknown_key"),
            ("dimensions/country.yaml", "syntax"),
            ("metrics/paid.yaml", "file_name"),
        ]
    );

    // What holds between the assets, and what can be projected.
    let ReleaseError::Findings(findings) = with(&|files| {
        files.retain(|file| file.path != "dimensions/region.yaml");
    }) else {
        panic!()
    };
    assert!(
        findings
            .iter()
            .all(|finding| finding.issue.rule == "unresolved"),
        "{findings:#?}"
    );
    assert!(!findings.is_empty());
    let message = ReleaseError::Findings(findings).to_string();
    assert!(
        message.contains("datasets/policies /fields/2/dimension"),
        "{message}"
    );

    // The directory holds what it held.
    assert_eq!(scratch.keys().len(), assets.len());
}

fn tool(arguments: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_ppcube-release"))
        .args(arguments)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

// scenario: P1-REL-006
#[test]
fn the_command_checks_without_writing_and_releases() {
    let scratch = Scratch::with_assets();
    let root = scratch.0.to_string_lossy().into_owned();
    let before = scratch.keys();

    let (code, out, _) = tool(&["check", "--repository", &root, "--line", LINE]);
    assert_eq!(code, 0);
    assert!(
        out.starts_with(&format!("ok: {} assets, model sha256:", before.len())),
        "{out}"
    );
    assert_eq!(scratch.keys(), before, "a check writes nothing");

    let (code, out, _) = tool(&[
        "release",
        "--repository",
        &root,
        "--line",
        LINE,
        "--version",
        "2026-12",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.starts_with("released property/claims/2026-12: "),
        "{out}"
    );
    let (_, scan) = scanned(&scratch.0);
    assert_eq!(scan.loaded, ["property/claims/2026-12"]);

    let (code, out, error) = tool(&[
        "release",
        "--repository",
        &root,
        "--line",
        LINE,
        "--version",
        "2026-12",
    ]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(error.contains("already in the repository"), "{error}");

    // A fault of the assets is told with its file, on the error stream.
    scratch.write(
        &format!("{LINE}/assets/metrics/paid_total.yaml"),
        "id: paid_total\nversion: 1\n",
    );
    let (code, out, error) = tool(&["check", "--repository", &root, "--line", LINE]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(
        error.contains("metrics/paid_total.yaml /: The key `name` is missing [required]"),
        "{error}"
    );

    for arguments in [
        &[][..],
        &["publish", "--repository", &root, "--line", LINE],
        &["check", "--repository", &root],
        &[
            "check",
            "--repository",
            &root,
            "--line",
            LINE,
            "--version",
            "v1",
        ],
        &["release", "--repository", &root, "--line", LINE],
        &[
            "check",
            "--repository",
            &root,
            "--line",
            LINE,
            "--line",
            LINE,
        ],
        &["check", "--repository", &root, "--line", LINE, "--force"],
        &["check", "--repository"],
    ] {
        let (code, out, error) = tool(arguments);
        assert_eq!((code, out.as_str()), (2, ""), "{arguments:?}");
        assert!(error.contains("usage:"), "{arguments:?}: {error}");
    }
}
