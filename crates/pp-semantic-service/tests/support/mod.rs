//! A repository with one release of the assets the execution cases are on.

#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use pp_semantic_release::{build, publish, AssetFile, Directory};

pub const LINE: &str = "claims";
pub const VERSION: &str = "v1";

/// A directory for one test, removed when the test ends.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "ppcube-service-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }

    /// With `files` released as `LINE/VERSION`.
    pub fn released(files: &[AssetFile]) -> Self {
        let scratch = Self::new();
        scratch.release(VERSION, files);
        scratch
    }

    pub fn release(&self, version: &str, files: &[AssetFile]) {
        let release = build(version, files).unwrap_or_else(|error| panic!("{error}"));
        publish(&self.repository(), LINE, &release).unwrap();
    }

    pub fn repository(&self) -> Directory {
        Directory::new(&self.0)
    }

    pub fn path(&self, key: &str) -> PathBuf {
        self.0.join(key)
    }

    pub fn write(&self, key: &str, text: &str) {
        let path = self.path(key);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn assets() -> Vec<AssetFile> {
    pp_cube_conformance::semantic::ASSETS
        .iter()
        .map(|(_, place, text)| AssetFile {
            path: format!("{place}.yaml"),
            text: (*text).to_owned(),
        })
        .collect()
}

/// The service as a process, listening on a port of its own choosing.
pub struct Process {
    child: std::process::Child,
    pub address: String,
}

impl Process {
    /// Starts the service on `scratch` with `connections` as its connection
    /// file and whatever else `more` says.
    pub fn start(scratch: &Scratch, connections: &str, more: &[&str]) -> Self {
        use std::io::BufRead;
        scratch.write("connections.yaml", connections);
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ppcube-metric-service"))
            .args(["--listen", "127.0.0.1:0", "--log", "off", "--repository"])
            .arg(&scratch.0)
            .arg("--connections")
            .arg(scratch.path("connections.yaml"))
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
