//! Cases on a model that nobody wrote: it is projected from semantic assets.
//!
//! The assets in `fixtures/assets` describe four tables of the insurance
//! fixture as datasets, a view over them and ten technical metrics. Their
//! projection is part of the model every case is compiled against, so the
//! engine tiers execute it, and Cube Core is given it, like any other model.
//! Expected rows are computed from the fixture rows by hand.

use pp_semantic_model::{load, AssetKind, Catalogue};
use pp_semantic_projection::{project, to_yaml};
use serde_json::Value;

use crate::cases::{Declared, Fixture, Group};

macro_rules! assets {
    ($($kind:ident $directory:literal [$($name:literal),* $(,)?]),* $(,)?) => {
        &[$($((AssetKind::$kind, concat!($directory, "/", $name),
            include_str!(concat!("../fixtures/assets/", $directory, "/", $name, ".yaml")))),*),*]
    };
}

/// Every asset document: kind, place and text.
pub const ASSETS: &[(AssetKind, &str, &str)] = assets![
    Dimension "dimensions" ["loss_cause", "loss_line", "payment_date", "payment_kind"],
    Dataset "datasets" ["claim_rows", "payment_rows", "policy_rows", "product_rows"],
    View "views" ["paid_claims"],
    BusinessMetric "metrics" [
        "collision_paid", "indemnity_severity", "paid_after_expenses", "paid_change",
        "paid_growth", "paid_losses", "paid_net_of_expenses", "paid_per_claim",
        "paid_prior_year", "paid_year_to_date",
    ],
    TechnicalMetric "technical-metrics" [
        "m_collision_paid", "m_indemnity_severity", "m_net_of_expenses", "m_paid",
        "m_paid_after_expenses", "m_paid_change", "m_paid_growth", "m_paid_per_claim",
        "m_paid_prior_year", "m_paid_ytd",
    ],
];

/// The assets as one catalogue.
pub fn catalogue() -> Result<Catalogue, String> {
    let mut assets = Vec::new();
    for (kind, place, text) in ASSETS {
        assets.push(load(*kind, text).map_err(|issues| {
            let issues: Vec<String> = issues.iter().map(ToString::to_string).collect();
            format!("{place}: {}", issues.join("; "))
        })?);
    }
    Ok(Catalogue::new(assets))
}

/// The projected model as YAML.
pub fn model_yaml() -> Result<String, String> {
    let projection = project(&catalogue()?).map_err(|findings| {
        let findings: Vec<String> = findings.iter().map(ToString::to_string).collect();
        findings.join("; ")
    })?;
    Ok(to_yaml(&projection.model))
}

fn case(
    name: &'static str,
    query: &str,
    security: &'static str,
    columns: &[&str],
    rows: &str,
) -> Declared {
    let rows: Vec<Vec<Value>> = serde_json::from_str(rows).unwrap_or_default();
    Declared {
        name,
        group: Group::Domain,
        fixture: Fixture::Insurance,
        query: query.to_owned(),
        timezone: "UTC",
        security,
        columns: columns.iter().map(|column| (*column).into()).collect(),
        rows,
    }
}

const LINE: &str = r#""dimensions":["paid_claims.line_of_business"],"order":[["paid_claims.line_of_business","asc"]]"#;
const IN_2026: &str = r#""timeDimensions":[{"dimension":"paid_claims.paid_at","dateRange":["2026-01-01","2026-12-31"]}]"#;
const YEAR_2026: &str = r#""timeDimensions":[{"dimension":"paid_claims.paid_at","granularity":"year","dateRange":["2026-01-01","2026-12-31"]}]"#;

/// The payments of the fixture, by line of business: motor 700 and 50 in
/// 2025, then 500, 4000 and 250; liability 3000 and 400; property 300. The
/// payment of 50 is under the dataset's mandatory filter and is in no result.
pub fn cases() -> Vec<Declared> {
    let by_line = |metric: &str, rest: &str| {
        format!(r#"{{"measures":["paid_claims.{metric}"],{LINE}{rest}}}"#)
    };
    vec![
        // A copy of a measure. Motor is 5450, not 5500: the mandatory filter.
        case(
            "sl_paid_by_line",
            &by_line("m_paid", ""),
            "",
            &["paid_claims__line_of_business", "paid_claims__m_paid"],
            r#"[["LIABILITY",3400],["MOTOR",5450],["PROPERTY",300]]"#,
        ),
        // A filter stated on the input of a ratio; claims are counted once each.
        case(
            "sl_indemnity_severity_by_line",
            &by_line("m_indemnity_severity", &format!(",{IN_2026}")),
            "",
            &[
                "paid_claims__line_of_business",
                "paid_claims__m_indemnity_severity",
            ],
            r#"[["LIABILITY",3000],["MOTOR",2250],["PROPERTY",300]]"#,
        ),
        // A derived metric. Property has no expense in 2026: nothing to subtract, and no value.
        case(
            "sl_net_of_expenses_by_line",
            &by_line("m_net_of_expenses", &format!(",{IN_2026}")),
            "",
            &[
                "paid_claims__line_of_business",
                "paid_claims__m_net_of_expenses",
            ],
            r#"[["LIABILITY",3000],["MOTOR",4500],["PROPERTY",null]]"#,
        ),
        // A shift of a year: what 2026 shows is what was paid in 2025.
        case(
            "sl_paid_prior_year",
            &by_line("m_paid_prior_year", &format!(",{YEAR_2026}")),
            "",
            &[
                "paid_claims__line_of_business",
                "paid_claims__paid_at_year",
                "paid_claims__m_paid_prior_year",
            ],
            r#"[["MOTOR",{"timestamp":"2026-01-01T00:00:00"},700]]"#,
        ),
        // The year against the year before; a line with no year before has no change.
        case(
            "sl_paid_change_by_line",
            &by_line("m_paid_change", &format!(",{YEAR_2026}")),
            "",
            &[
                "paid_claims__line_of_business",
                "paid_claims__paid_at_year",
                "paid_claims__m_paid_change",
            ],
            r#"[["LIABILITY",{"timestamp":"2026-01-01T00:00:00"},null],["MOTOR",{"timestamp":"2026-01-01T00:00:00"},4050],["PROPERTY",{"timestamp":"2026-01-01T00:00:00"},null]]"#,
        ),
        // A window from the start of the year; April pays nothing and the total stands.
        case(
            "sl_paid_year_to_date_by_month",
            r#"{"measures":["paid_claims.m_paid_ytd"],"timeDimensions":[{"dimension":"paid_claims.paid_at","granularity":"month","dateRange":["2026-01-01","2026-06-30"]}],"order":[["paid_claims.paid_at","asc"]]}"#,
            "",
            &["paid_claims__paid_at_month", "paid_claims__m_paid_ytd"],
            r#"[[{"timestamp":"2026-01-01T00:00:00"},3000],[{"timestamp":"2026-02-01T00:00:00"},3400],[{"timestamp":"2026-03-01T00:00:00"},3900],[{"timestamp":"2026-04-01T00:00:00"},3900],[{"timestamp":"2026-05-01T00:00:00"},7900],[{"timestamp":"2026-06-01T00:00:00"},8450]]"#,
        ),
        // A metric built on another metric.
        case(
            "sl_paid_per_claim_by_line",
            &by_line("m_paid_per_claim", &format!(",{IN_2026}")),
            "",
            &[
                "paid_claims__line_of_business",
                "paid_claims__m_paid_per_claim",
            ],
            r#"[["LIABILITY",3400],["MOTOR",2375],["PROPERTY",300]]"#,
        ),
        // A filter on a field of another dataset than the measure's.
        case(
            "sl_collision_paid_by_line",
            &by_line("m_collision_paid", ""),
            "",
            &[
                "paid_claims__line_of_business",
                "paid_claims__m_collision_paid",
            ],
            r#"[["LIABILITY",null],["MOTOR",1200],["PROPERTY",null]]"#,
        ),
        // The same difference with the expenses counting as zero where there
        // are none: property keeps what was paid.
        case(
            "sl_paid_after_expenses_by_line",
            &by_line("m_paid_after_expenses", &format!(",{IN_2026}")),
            "",
            &[
                "paid_claims__line_of_business",
                "paid_claims__m_paid_after_expenses",
            ],
            r#"[["LIABILITY",3000],["MOTOR",4500],["PROPERTY",300]]"#,
        ),
        // The year against the year before, a year with nothing paid counting
        // as zero: liability and property grow by all they paid.
        case(
            "sl_paid_growth_by_line",
            &by_line("m_paid_growth", &format!(",{YEAR_2026}")),
            "",
            &[
                "paid_claims__line_of_business",
                "paid_claims__paid_at_year",
                "paid_claims__m_paid_growth",
            ],
            r#"[["LIABILITY",{"timestamp":"2026-01-01T00:00:00"},3400],["MOTOR",{"timestamp":"2026-01-01T00:00:00"},4050],["PROPERTY",{"timestamp":"2026-01-01T00:00:00"},300]]"#,
        ),
        // A security filter on a member of the view narrows the metric.
        case(
            "security_on_projected_view",
            &by_line("m_paid", ""),
            r#"{"filters":[{"member":"paid_claims.line_of_business","operator":"equals","values":["MOTOR"]}]}"#,
            &["paid_claims__line_of_business", "paid_claims__m_paid"],
            r#"[["MOTOR",5450]]"#,
        ),
    ]
}
