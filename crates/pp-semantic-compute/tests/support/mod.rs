//! A release of the assets the execution cases are on, in a directory of
//! its own.

#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use pp_semantic_compute::Snapshot;
use pp_semantic_release::{build, publish, AssetFile, Directory};

pub const LINE: &str = "claims";
pub const VERSION: &str = "v1";

/// A directory for one test, removed when the test ends.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "ppcube-compute-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }

    /// With `files` released as `LINE/VERSION`.
    pub fn released(files: &[AssetFile]) -> Self {
        let scratch = Self::new();
        let release = build(VERSION, files).unwrap_or_else(|error| panic!("{error}"));
        publish(&scratch.repository(), LINE, &release).unwrap();
        scratch
    }

    pub fn repository(&self) -> Directory {
        Directory::new(&self.0)
    }

    pub fn root(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }

    pub fn path(&self, key: &str) -> PathBuf {
        self.0.join(key)
    }

    pub fn write(&self, key: &str, text: &str) {
        let path = self.path(key);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot::open(&self.repository(), LINE, VERSION).unwrap_or_else(|error| panic!("{error}"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The assets the execution cases are on: one view on four datasets, eight
/// metrics, and the insurance fixture as their data.
pub fn assets() -> Vec<AssetFile> {
    pp_cube_conformance::semantic::ASSETS
        .iter()
        .map(|(_, place, text)| AssetFile {
            path: format!("{place}.yaml"),
            text: (*text).to_owned(),
        })
        .collect()
}
