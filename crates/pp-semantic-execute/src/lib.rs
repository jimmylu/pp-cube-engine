//! Executes one compiled statement on an engine and returns its rows.
//!
//! The statement is what the kernel compiled: its SQL goes to the engine
//! unchanged, its parameters apart from it, its session properties as the
//! engine takes them. There is no way in for SQL written elsewhere, and no
//! statement but a query is sent.
//!
//! An error says what kind of failure it was and never carries what the
//! engine wrote, a parameter's value or a credential.

mod config;
mod doris;
mod druid;
mod http;
mod presto;

use std::fmt;

use pp_cube_compile::Compiled;
use serde_json::Value;

pub use config::{ConfigError, Connection, Connections, Engine};

/// The rows of a statement, as the engine's protocol gave them.
///
/// A cell is JSON as it arrived: a number, text, a boolean or nothing. An
/// engine writes some types as text, a timestamp and an exact decimal among
/// them, and each engine in its own form.
#[derive(Debug, Clone, PartialEq)]
pub struct Rows {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}

/// Why a statement gave no rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecuteError {
    /// The engine of the connection is not one this crate executes on.
    Unsupported(String),
    /// A parameter that cannot be given to the engine.
    Parameter(&'static str),
    /// No answer: the engine could not be reached.
    Unreachable,
    /// No answer within the connection's time.
    Timeout,
    /// The engine answered a request with this HTTP status.
    Status(u16),
    /// The engine refused the statement. The name is the engine's own
    /// category, such as `SYNTAX_ERROR`, where it gives one; never its message.
    Engine { name: Option<String> },
    /// The answer was not what the engine's protocol says.
    Protocol(&'static str),
    /// More rows, or a larger answer, than the caller allowed.
    TooLarge,
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(engine) => write!(f, "statements are not executed on {engine} yet"),
            Self::Parameter(what) => write!(f, "a parameter cannot be given to the engine: {what}"),
            Self::Unreachable => f.write_str("the engine could not be reached"),
            Self::Timeout => f.write_str("the engine did not answer in time"),
            Self::Status(status) => write!(f, "the engine answered with status {status}"),
            Self::Engine { name: Some(name) } => {
                write!(f, "the engine refused the statement: {name}")
            }
            Self::Engine { name: None } => f.write_str("the engine refused the statement"),
            Self::Protocol(what) => write!(f, "the engine's answer was not understood: {what}"),
            Self::TooLarge => f.write_str("the answer is larger than allowed"),
        }
    }
}

impl std::error::Error for ExecuteError {}

/// Executes `compiled` on the engine of `connection` and returns its rows,
/// at most `max_rows` of them: one more is an error, not a truncation.
///
/// The statement has to be compiled for `connection.dialect()`.
pub fn execute(
    connection: &Connection,
    compiled: &Compiled,
    max_rows: usize,
) -> Result<Rows, ExecuteError> {
    match connection.engine() {
        Engine::Presto => presto::execute(connection, compiled, max_rows),
        Engine::Druid => druid::execute(connection, compiled, max_rows),
        Engine::Doris => doris::execute(connection, compiled, max_rows),
    }
}
