//! What the service counts, for a host to expose in the Prometheus text format.
//!
//! Labels come from fixed sets, the call and how it ended. Nothing of a
//! request is counted by: no release, no metric, no query.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};

use tokio::sync::Semaphore;

use crate::releases::Releases;

/// The counters of one service.
pub struct Telemetry {
    requests: Mutex<BTreeMap<(&'static str, &'static str), u64>>,
    releases: Arc<Releases>,
    computing: Arc<Semaphore>,
    max_computing: usize,
}

impl Telemetry {
    pub(crate) fn new(
        releases: Arc<Releases>,
        computing: Arc<Semaphore>,
        max_computing: usize,
    ) -> Self {
        Telemetry {
            requests: Mutex::new(BTreeMap::new()),
            releases,
            computing,
            max_computing,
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

    /// The counters as text: calls by how they ended, the computations
    /// running now and their limit, the releases kept open, and the version.
    pub fn render(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "# TYPE ppcube_metric_requests_total counter");
        let requests = self
            .requests
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for ((rpc, outcome), count) in requests.iter() {
            let _ = writeln!(
                text,
                "ppcube_metric_requests_total{{rpc=\"{rpc}\",outcome=\"{outcome}\"}} {count}"
            );
        }
        let computing = self
            .max_computing
            .saturating_sub(self.computing.available_permits());
        for (name, value) in [
            ("ppcube_metric_computing", computing),
            ("ppcube_metric_computing_limit", self.max_computing),
            ("ppcube_metric_releases_open", self.releases.len()),
        ] {
            let _ = writeln!(text, "# TYPE {name} gauge\n{name} {value}");
        }
        let _ = writeln!(
            text,
            "# TYPE ppcube_metric_build_info gauge\nppcube_metric_build_info{{version=\"{}\"}} 1",
            env!("CARGO_PKG_VERSION")
        );
        text
    }
}
