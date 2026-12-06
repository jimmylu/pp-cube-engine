//! Plan, compile, execute, answer.

use std::fmt;

use pp_cube_compile::{compile, CompileContext, Compiled, DialectId};
use pp_cube_model::load_query;
use pp_semantic_execute::{execute, Connections, ExecuteError, Rows};
use pp_semantic_metric::{plan, ColumnKind, MetricQuery, Plan, Refusal};
use serde_json::Value;

use crate::answer::{
    Answer, AnswerColumn, Basis, MetricBasis as Metric, ReleaseBasis as Release,
    StatementBasis as Statement,
};
use crate::snapshot::{sha256, Snapshot};

/// More rows than a query may ask for; see the limit of a query.
pub const MAX_ROWS: usize = 50_000;

/// Why there is no answer.
#[derive(Debug, Clone, PartialEq)]
pub enum ComputeError {
    /// The query cannot be planned; the refusal says why.
    Refused(Refusal),
    /// The release cannot be computed on.
    Release(String),
    /// The kernel did not compile the plan. Its message names a member or a
    /// rule and carries no SQL.
    Compile(String),
    /// Nothing says where the data source of the implementation is.
    NoConnection(String),
    /// The engine gave no rows; the kind, and nothing of what it wrote.
    Execute(ExecuteError),
    /// The rows are not the ones the statement was compiled to return.
    Answer(&'static str),
}

impl fmt::Display for ComputeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => refusal.fmt(f),
            Self::Release(message) => f.write_str(message),
            Self::Compile(message) => write!(f, "The plan does not compile: {message}"),
            Self::NoConnection(data_source) => {
                write!(
                    f,
                    "There is no connection for the data source `{data_source}`"
                )
            }
            Self::Execute(error) => write!(f, "The statement gave no rows: {error}"),
            Self::Answer(what) => write!(f, "The engine's rows are not the answer: {what}"),
        }
    }
}

impl std::error::Error for ComputeError {}

impl From<Refusal> for ComputeError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

/// Where statements run: for a data source, which dialect to compile for,
/// and the rows of a compiled statement.
pub trait Engines {
    fn dialect(&self, data_source: &str) -> Option<DialectId>;
    fn run(
        &self,
        data_source: &str,
        compiled: &Compiled,
        max_rows: usize,
    ) -> Result<Rows, ExecuteError>;
}

impl Engines for Connections {
    fn dialect(&self, data_source: &str) -> Option<DialectId> {
        self.get(data_source)
            .map(pp_semantic_execute::Connection::dialect)
    }

    fn run(
        &self,
        data_source: &str,
        compiled: &Compiled,
        max_rows: usize,
    ) -> Result<Rows, ExecuteError> {
        match self.get(data_source) {
            Some(connection) => execute(connection, compiled, max_rows),
            None => Err(ExecuteError::Unreachable),
        }
    }
}

/// A time as the engines write one, to `2026-01-01T00:00:00`: Presto puts a
/// space between day and time, Druid ends with a zone, both add fractions.
fn time(cell: &Value) -> Option<Value> {
    let Value::String(text) = cell else {
        return cell.is_null().then_some(Value::Null);
    };
    let bytes = text.as_bytes();
    let shaped = bytes.len() >= 19
        && bytes[..19].iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            10 => *byte == b' ' || *byte == b'T',
            13 | 16 => *byte == b':',
            _ => byte.is_ascii_digit(),
        });
    shaped.then(|| Value::String(format!("{}T{}", &text[..10], &text[11..19])))
}

/// The metric as a number. An engine may write a decimal as text.
fn number(cell: &Value) -> Option<Value> {
    match cell {
        Value::Null | Value::Number(_) => Some(cell.clone()),
        Value::String(text) => text
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number),
        _ => None,
    }
}

/// The engine's rows as the plan's columns, in the plan's order.
fn rows_of(plan: &Plan, compiled: &Compiled, rows: Rows) -> Result<Vec<Vec<Value>>, ComputeError> {
    // Each planned member, to the place of its column in the engine's rows.
    let mut places = Vec::with_capacity(plan.columns.len());
    for column in &plan.columns {
        let alias = compiled
            .columns
            .iter()
            .find(|one| one.member == column.member)
            .map(|one| one.alias.as_str())
            .ok_or(ComputeError::Answer("a planned member was not compiled"))?;
        let place = rows
            .columns
            .iter()
            .position(|name| name.eq_ignore_ascii_case(alias))
            .ok_or(ComputeError::Answer("a compiled column is missing"))?;
        places.push((place, column.kind));
    }
    rows.rows
        .into_iter()
        .map(|row| {
            places
                .iter()
                .map(|(place, kind)| {
                    let cell = row
                        .get(*place)
                        .ok_or(ComputeError::Answer("a row is shorter than its columns"))?;
                    match kind {
                        ColumnKind::Dimension => Ok(cell.clone()),
                        ColumnKind::Time => {
                            time(cell).ok_or(ComputeError::Answer("a time is not a time"))
                        }
                        ColumnKind::Metric => {
                            number(cell).ok_or(ComputeError::Answer("a value is not a number"))
                        }
                    }
                })
                .collect()
        })
        .collect()
}

/// Computes `query` on `snapshot`: the plan, compiled for the engine of the
/// chosen implementation's data source, executed there.
pub fn compute(
    snapshot: &Snapshot,
    query: &MetricQuery,
    engines: &dyn Engines,
) -> Result<Answer, ComputeError> {
    let plan = plan(&snapshot.bindings, query)?;
    let data_source = plan.implementation.data_source.clone();
    let dialect = engines
        .dialect(&data_source)
        .ok_or_else(|| ComputeError::NoConnection(data_source.clone()))?;
    let cube = load_query(&plan.query.to_string())
        .map_err(|error| ComputeError::Compile(error.to_string()))?;
    let context = CompileContext {
        request_id: String::new(),
        dialect,
        timezone: plan.timezone.clone(),
        security_filters: Vec::new(),
    };
    let compiled = compile(&snapshot.model, &cube, &context)
        .map_err(|error| ComputeError::Compile(error.to_string()))?;

    // One row more than asked for is an error of the engine, not a result.
    let max_rows = query.limit.map_or(MAX_ROWS, |limit| limit as usize);
    let rows = engines
        .run(&data_source, &compiled, max_rows)
        .map_err(ComputeError::Execute)?;
    let rows = rows_of(&plan, &compiled, rows)?;

    let fingerprint = compiled
        .fingerprint
        .iter()
        .fold(String::new(), |mut hex, byte| {
            hex.push_str(&format!("{byte:02x}"));
            hex
        });
    Ok(Answer {
        columns: plan
            .columns
            .iter()
            .map(|column| AnswerColumn {
                id: column.id.clone(),
                kind: column.kind,
            })
            .collect(),
        rows,
        basis: Basis {
            release: Release {
                line: snapshot.line.clone(),
                version: snapshot.version.clone(),
                model_digest: snapshot.model_digest.clone(),
                bindings_digest: snapshot.bindings_digest.clone(),
            },
            metric: Metric {
                id: plan.metric,
                version: plan.metric_version,
                name: plan.name,
                unit: plan.unit,
                precision: plan.precision,
            },
            implementation: plan.implementation,
            considered: plan.considered,
            query: query.clone(),
            cube_query: plan.query,
            timezone: plan.timezone,
            statement: Statement {
                data_source,
                engine: dialect.name().to_owned(),
                fingerprint,
                sql_digest: sha256(&compiled.sql),
                parameters: compiled.parameters.len(),
            },
        },
    })
}
