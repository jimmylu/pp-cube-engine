//! A repository with the releases of the example assets of the meta-model.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use pp_semantic_catalogue_service::grpc::Service;
use pp_semantic_catalogue_service::Releases;
use pp_semantic_release::{assets_digest, build_checked, publish, AssetFile, Checks, Directory};
use serde_json::json;

pub const LINE: &str = "property/claims";
pub const VERSION: &str = "v1";

/// A directory for one test, removed when the test ends.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "ppcube-catalogue-service-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }

    /// With the example assets released as `LINE/VERSION`, without a report
    /// of data checks.
    pub fn released() -> Self {
        let scratch = Self::new();
        scratch.release(VERSION, None);
        scratch
    }

    /// With the example assets released as `LINE/VERSION` with a report of
    /// their data checks, and again as `LINE/v2` without one.
    pub fn released_with_report() -> Self {
        let scratch = Self::new();
        scratch.release(VERSION, Some(&report()));
        scratch.release("v2", None);
        scratch
    }

    /// Publishes the example assets as `LINE/version`.
    pub fn release(&self, version: &str, report: Option<&str>) {
        let release = build_checked(
            version,
            &examples(),
            &Checks {
                report,
                required: false,
            },
        )
        .unwrap_or_else(|error| panic!("{error}"));
        publish(&self.repository(), LINE, &release).unwrap();
    }

    pub fn repository(&self) -> Directory {
        Directory::new(&self.0)
    }

    pub fn path(&self, key: &str) -> PathBuf {
        self.0.join(key)
    }

    pub fn read(&self, key: &str) -> String {
        std::fs::read_to_string(self.path(key)).unwrap()
    }

    pub fn write(&self, key: &str, text: &str) {
        let path = self.path(key);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn remove(&self, key: &str) {
        std::fs::remove_file(self.path(key)).unwrap();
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
pub fn examples() -> Vec<AssetFile> {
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

/// A report of the data checks of the example assets, as the data checks
/// write one: two checks of a dataset, one of a technical metric, one that
/// did not run.
pub fn report() -> String {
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
            "assets": assets_digest(&examples()),
            "period": { "from": "2026-01-01", "to": "2026-03-31" },
            "passed": 2,
            "failed": 1,
            "not_run": 1,
            "checks": checks,
        })
    )
}

/// The service on the scratch repository, keeping eight releases open.
pub fn service(scratch: &Scratch) -> Service {
    Service::new(Arc::new(Releases::new(scratch.repository(), 8)))
}

/// The service as a process, listening on a port of its own choosing.
pub struct Process {
    child: std::process::Child,
    pub address: String,
}

impl Process {
    /// Starts the service on `scratch` with whatever else `more` says.
    pub fn start(scratch: &Scratch, more: &[&str]) -> Self {
        use std::io::BufRead;
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ppcube-catalogue-service"))
            .args(["--listen", "127.0.0.1:0", "--log", "off", "--repository"])
            .arg(&scratch.0)
            .args(more)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        std::io::BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let address = line
            .trim()
            .strip_prefix("listening ")
            .unwrap_or_else(|| panic!("the service said {line:?}"))
            .to_owned();
        Process { child, address }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
