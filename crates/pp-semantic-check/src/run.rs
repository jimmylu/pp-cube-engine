//! Asking the questions of a plan and judging the answers.

use std::collections::BTreeMap;
use std::sync::Arc;

use pp_cube_compile::{compile, CompileContext, Compiled};
use pp_cube_model::{load_query, Model};
use pp_semantic_execute::{execute, Connections, Rows};
use serde::Serialize;
use serde_json::Value;

use crate::plan::{Check, CheckKind, Expectation, Plan, Question};
use crate::report::Reported;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    /// The engine answered, and the answer is not what the check expects.
    Failed,
    /// There is no answer to judge: the check could not be asked.
    NotRun,
}

/// A cell as a number: a number, or one an engine wrote as text.
fn number(cell: &Value) -> Option<f64> {
    cell.as_f64()
        .or_else(|| cell.as_str()?.trim().parse().ok())
        .filter(|number: &f64| number.is_finite())
}

fn shown(cell: &Value) -> String {
    match cell {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// Whether `actual` is `expected`, give or take `tolerance` as a fraction of
/// the expected value. Where zero is expected, zero is.
fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance * expected.abs()
}

/// The month of a time cell, in either engine's writing of it.
fn month(cell: &Value) -> Option<String> {
    let text = cell.as_str()?;
    let month = text.get(..7)?;
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    (digits(&month[..4]) && &month[4..5] == "-" && digits(&month[5..])).then(|| month.to_owned())
}

/// Judges the answers of a check. One set of rows a question, in order.
pub fn evaluate(check: &Check, answers: &[Rows]) -> (Outcome, String) {
    let failed = |detail: String| (Outcome::Failed, detail);
    let passed = || (Outcome::Passed, String::new());
    match (&check.expectation, answers) {
        (Expectation::Runs, [_]) => passed(),
        (Expectation::NoRows, [rows]) => match rows.rows.first() {
            None => passed(),
            Some(row) => {
                let (count, key) = row
                    .split_last()
                    .map_or((&Value::Null, &[][..]), |(c, k)| (c, k));
                let key: Vec<String> = key.iter().map(shown).collect();
                failed(format!(
                    "({}) occurs {} times",
                    key.join(", "),
                    number(count).map_or_else(|| shown(count), |count| count.to_string())
                ))
            }
        },
        (
            Expectation::Value {
                expected,
                tolerance,
            },
            [rows],
        ) => {
            let [row] = rows.rows.as_slice() else {
                return failed(format!(
                    "{} rows where one value is expected",
                    rows.rows.len()
                ));
            };
            // The value is the measure: the last column, whatever comes before.
            match row.last().and_then(number) {
                None => failed(format!("no value where {expected} is expected")),
                Some(actual) if close(actual, *expected, *tolerance) => passed(),
                Some(actual) => failed(format!(
                    "{actual} where {expected} is expected, a difference of {} and more than the tolerance of {tolerance}",
                    actual - expected
                )),
            }
        }
        (Expectation::Agree { tolerance }, [primary, own]) => {
            let by_month = |rows: &Rows| -> Option<BTreeMap<String, Option<f64>>> {
                rows.rows
                    .iter()
                    .map(|row| Some((month(row.first()?)?, row.last().and_then(number))))
                    .collect()
            };
            let (Some(theirs), Some(ours)) = (by_month(primary), by_month(own)) else {
                return failed("a row without a month".to_owned());
            };
            let mut differences = Vec::new();
            for (month, expected) in &theirs {
                match (expected, ours.get(month)) {
                    (_, None) => differences.push(format!("{month}: no row, the primary has one")),
                    (None, Some(None)) => {}
                    (Some(expected), Some(Some(actual)))
                        if close(*actual, *expected, *tolerance) => {}
                    (expected, Some(actual)) => differences.push(format!(
                        "{month}: {} where the primary has {}",
                        actual.map_or("no value".to_owned(), |v| v.to_string()),
                        expected.map_or("no value".to_owned(), |v| v.to_string())
                    )),
                }
            }
            for month in ours.keys().filter(|month| !theirs.contains_key(*month)) {
                differences.push(format!("{month}: a row, the primary has none"));
            }
            if differences.is_empty() {
                passed()
            } else {
                let more = differences.len().saturating_sub(3);
                differences.truncate(3);
                let mut detail = differences.join("; ");
                if more > 0 {
                    detail.push_str(&format!("; and {more} more"));
                }
                failed(detail)
            }
        }
        _ => (
            Outcome::NotRun,
            "the check has another number of answers than questions".to_owned(),
        ),
    }
}

/// What answers one question: the rows, or why there are none.
pub type Ask<'a> = dyn FnMut(&Arc<Model>, &Question) -> Result<Rows, String> + 'a;

/// Runs the checks of `plan`. `ask` answers one question: the data source,
/// and the Cube query to compile on the plan's model and execute there. Its
/// error is why there is no answer, in words safe to keep.
pub fn run_with(plan: &Plan, ask: &mut Ask<'_>) -> Vec<Reported> {
    let model = Arc::new(plan.model.clone());
    plan.checks
        .iter()
        .map(|check| {
            let (outcome, detail) = match &check.not_planned {
                Some(reason) => (Outcome::NotRun, reason.clone()),
                None => {
                    let answers: Result<Vec<Rows>, String> = check
                        .questions
                        .iter()
                        .map(|question| ask(&model, question))
                        .collect();
                    match answers {
                        Ok(answers) => evaluate(check, &answers),
                        Err(reason) => (Outcome::NotRun, reason),
                    }
                }
            };
            Reported::of(check, outcome, detail)
        })
        .collect()
}

/// More rows than a check can need: a key check asks for one, a comparison
/// by month for one a month.
const MAX_ROWS: usize = 10_000;

fn compiled(
    model: &Arc<Model>,
    question: &Question,
    connections: &Connections,
) -> Result<(Compiled, pp_semantic_execute::Connection), String> {
    let connection = connections.get(&question.data_source).ok_or_else(|| {
        format!(
            "the connection file has no data source `{}`",
            question.data_source
        )
    })?;
    let query = load_query(&question.query.to_string()).map_err(|error| error.to_string())?;
    let context = CompileContext {
        request_id: String::new(),
        dialect: connection.dialect(),
        timezone: "UTC".into(),
        security_filters: Vec::new(),
    };
    let compiled = compile(model, &query, &context).map_err(|error| error.to_string())?;
    Ok((compiled, connection.clone()))
}

/// Runs the checks of `plan` on the engines of `connections`.
pub fn run(plan: &Plan, connections: &Connections) -> Vec<Reported> {
    run_with(plan, &mut |model, question| {
        let (compiled, connection) = compiled(model, question, connections)?;
        execute(&connection, &compiled, MAX_ROWS).map_err(|error| error.to_string())
    })
}

impl CheckKind {
    /// The word a report and an id use for the kind.
    pub fn name(self) -> &'static str {
        match self {
            CheckKind::DryRun => "dry_run",
            CheckKind::Grain => "grain",
            CheckKind::JoinKey => "join_key",
            CheckKind::Baseline => "baseline",
            CheckKind::Primary => "primary",
        }
    }
}
