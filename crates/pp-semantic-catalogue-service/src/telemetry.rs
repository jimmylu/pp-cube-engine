//! What the service counts, for a host to expose in the Prometheus text format.
//!
//! Labels come from fixed sets, the call and how it ended. Nothing of a
//! request is counted by: no release, no object, no identifier.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};

use crate::releases::Releases;

/// The counters of one service.
pub struct Telemetry {
    requests: Mutex<BTreeMap<(&'static str, &'static str), u64>>,
    releases: Arc<Releases>,
}

impl Telemetry {
    pub(crate) fn new(releases: Arc<Releases>) -> Self {
        Telemetry {
            requests: Mutex::new(BTreeMap::new()),
            releases,
        }
    }

    /// One call ended as `outcome`.
    pub(crate) fn count(&self, rpc: &'static str, outcome: &'static str) {
        *self
            .requests
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .entry((rpc, outcome))
            .or_default() += 1;
    }

    /// The counters as text: calls by how they ended, the releases kept
    /// open, and the version.
    pub fn render(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "# TYPE ppcube_catalogue_requests_total counter");
        let requests = self
            .requests
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for ((rpc, outcome), count) in requests.iter() {
            let _ = writeln!(
                text,
                "ppcube_catalogue_requests_total{{rpc=\"{rpc}\",outcome=\"{outcome}\"}} {count}"
            );
        }
        let _ = writeln!(
            text,
            "# TYPE ppcube_catalogue_releases_open gauge\nppcube_catalogue_releases_open {}",
            self.releases.len()
        );
        let _ = writeln!(
            text,
            "# TYPE ppcube_catalogue_build_info gauge\nppcube_catalogue_build_info{{version=\"{}\"}} 1",
            env!("CARGO_PKG_VERSION")
        );
        text
    }
}
