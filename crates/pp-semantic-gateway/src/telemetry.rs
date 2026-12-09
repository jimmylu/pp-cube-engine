//! What the gateway counts, for a host to expose in the Prometheus text format.
//!
//! Labels come from fixed sets: the route as a pattern and how the request
//! ended. Nothing of a request is counted by: no person, no line, no version,
//! no object.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// The counters of one gateway.
#[derive(Default)]
pub struct Telemetry {
    requests: Mutex<BTreeMap<(&'static str, &'static str), u64>>,
    sessions: AtomicU64,
}

impl Telemetry {
    /// One request on `route` ended as `outcome`.
    pub fn count(&self, route: &'static str, outcome: &'static str) {
        *self
            .requests
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .entry((route, outcome))
            .or_default() += 1;
    }

    /// A person signed in.
    pub fn session_started(&self) {
        self.sessions.fetch_add(1, Ordering::Relaxed);
    }

    /// The counters as text: requests by route and outcome, sessions
    /// started, and the version.
    pub fn render(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "# TYPE ppcube_gateway_requests_total counter");
        let requests = self
            .requests
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for ((route, outcome), count) in requests.iter() {
            let _ = writeln!(
                text,
                "ppcube_gateway_requests_total{{route=\"{route}\",outcome=\"{outcome}\"}} {count}"
            );
        }
        let _ = writeln!(
            text,
            "# TYPE ppcube_gateway_sessions_started_total counter\nppcube_gateway_sessions_started_total {}",
            self.sessions.load(Ordering::Relaxed)
        );
        let _ = writeln!(
            text,
            "# TYPE ppcube_gateway_build_info gauge\nppcube_gateway_build_info{{version=\"{}\"}} 1",
            env!("CARGO_PKG_VERSION")
        );
        text
    }
}
