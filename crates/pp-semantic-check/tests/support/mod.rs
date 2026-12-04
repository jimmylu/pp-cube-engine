//! The assets the tests of the checks are on.

use pp_semantic_release::AssetFile;

const BASELINE: &str = "\
id: severity_2026
version: 1
metric: indemnity_severity
source: Worked out by hand from the rows of the fixture
rows:
  - period: { from: 2026-01-01, to: 2026-12-31 }
    where: { loss_line: MOTOR }
    value: 2250
  - period: { from: 2026-01-01, to: 2026-12-31 }
    where: { loss_line: LIABILITY }
    value: 3000
  - period: { from: 2026-01-01, to: 2026-12-31 }
    value: 1950
  - period: { from: 2024-01-01, to: 2024-12-31 }
    value: 1
";

const ALTERNATIVE: &str = "\
id: m_paid_again
version: 1
implements: { metric: paid_losses, version: 1 }
view: paid_claims
type: simple
input: paid
agg_time_dimension: paid_at
profile: { grain: detail, freshness: intraday, exactness: exact, role: alternative }
coverage: { from: 2025-07-01 }
priority: -1
";

/// The assets the conformance cases are on, with a baseline that the
/// severity names and a second implementation of paid losses.
pub fn assets() -> Vec<AssetFile> {
    let mut files: Vec<AssetFile> = pp_cube_conformance::semantic::ASSETS
        .iter()
        .map(|(_, place, text)| AssetFile {
            path: format!("{place}.yaml"),
            text: (*text).to_owned(),
        })
        .collect();
    let severity = files
        .iter_mut()
        .find(|file| file.path == "technical-metrics/m_indemnity_severity.yaml")
        .unwrap();
    severity.text.push_str(
        "coverage: { from: 2025-01-01 }\nbaseline: { source: severity_2026, tolerance: 0.001 }\n",
    );
    files.push(AssetFile {
        path: "baselines/severity_2026.yaml".to_owned(),
        text: BASELINE.to_owned(),
    });
    files.push(AssetFile {
        path: "technical-metrics/m_paid_again.yaml".to_owned(),
        text: ALTERNATIVE.to_owned(),
    });
    files
}
