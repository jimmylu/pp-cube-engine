//! What the checks found, as a document that can be kept with a release.

use pp_semantic_model::Period;
use serde::Serialize;

use crate::plan::{Check, CheckKind};
use crate::run::Outcome;

/// One check and how it ended.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reported {
    pub id: String,
    pub kind: CheckKind,
    pub asset: String,
    pub about: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<Period>,
    pub data_sources: Vec<String>,
    pub outcome: Outcome,
    /// For a failure, what was found; for a check that did not run, why.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub detail: String,
}

impl Reported {
    pub(crate) fn of(check: &Check, outcome: Outcome, detail: String) -> Self {
        let mut data_sources: Vec<String> = check
            .questions
            .iter()
            .map(|question| question.data_source.clone())
            .collect();
        data_sources.sort();
        data_sources.dedup();
        Reported {
            id: check.id.clone(),
            kind: check.kind,
            asset: check.asset.clone(),
            about: check.about.clone(),
            period: check.period.clone(),
            data_sources,
            outcome,
            detail,
        }
    }
}

/// The report of one run.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    /// The version of this document's own structure.
    pub schema: u32,
    /// The digest of the asset files that were checked.
    pub assets: String,
    /// The days that were asked about.
    pub period: Period,
    pub passed: usize,
    pub failed: usize,
    pub not_run: usize,
    pub checks: Vec<Reported>,
}

impl Report {
    pub fn new(assets: String, period: Period, checks: Vec<Reported>) -> Self {
        let count = |outcome| {
            checks
                .iter()
                .filter(|check| check.outcome == outcome)
                .count()
        };
        Report {
            schema: 1,
            assets,
            period,
            passed: count(Outcome::Passed),
            failed: count(Outcome::Failed),
            not_run: count(Outcome::NotRun),
            checks,
        }
    }

    /// Whether every check ran and passed. A check that did not run has
    /// shown nothing.
    pub fn all_passed(&self) -> bool {
        self.failed == 0 && self.not_run == 0 && !self.checks.is_empty()
    }

    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }
}
