//! Presto, by its HTTP statement protocol: one statement posted, its pages
//! followed until there is no next one.

use std::time::{Duration, Instant};

use pp_cube_compile::{Compiled, Parameter};
use serde_json::Value;

use crate::config::Connection;
use crate::http::{agent, authorization, failure, json, remaining};
use crate::{ExecuteError, Rows};

/// The name the statement is prepared under, for the one request.
const PREPARED: &str = "ppcube";

/// A value as a SQL literal for `EXECUTE … USING`. The compiled SQL is never
/// touched: it travels with its placeholders, as the prepared statement.
fn literal(parameter: &Parameter) -> Result<String, ExecuteError> {
    match parameter {
        Parameter::Null => Ok("NULL".to_owned()),
        Parameter::Bool(true) => Ok("TRUE".to_owned()),
        Parameter::Bool(false) => Ok("FALSE".to_owned()),
        Parameter::Number(number) if number.is_finite() => Ok(format!("DOUBLE '{number:?}'")),
        Parameter::Number(_) => Err(ExecuteError::Parameter("a number that is not finite")),
        Parameter::Text(text) if text.contains('\0') => {
            Err(ExecuteError::Parameter("text with a NUL character"))
        }
        Parameter::Text(text) => Ok(format!("'{}'", text.replace('\'', "''"))),
    }
}

/// Text as a form value: what the engine decodes a header's value from.
fn form_encoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// The engine's own category of an error, when it is a plain name.
fn error_name(error: &Value) -> Option<String> {
    let name = error.get("errorName")?.as_str()?;
    let plain = !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    plain.then(|| name.to_owned())
}

struct Run<'a> {
    connection: &'a Connection,
    agent: ureq::Agent,
    headers: Vec<(&'static str, String)>,
    deadline: Instant,
    /// The page to ask for next; what is cancelled when a run ends early.
    next: Option<String>,
}

impl Run<'_> {
    fn pages(&mut self, statement: &str, max_rows: usize) -> Result<Rows, ExecuteError> {
        let mut columns: Option<Vec<String>> = None;
        let mut rows = Vec::new();
        let first = format!("{}/v1/statement", self.connection.origin());
        loop {
            let left = remaining(self.deadline)?;
            let response = match &self.next {
                None => {
                    let mut request = self.agent.post(&first);
                    for (name, value) in &self.headers {
                        request = request.header(*name, value);
                    }
                    request
                        .config()
                        .timeout_global(Some(left))
                        .build()
                        .send(statement)
                }
                Some(page) => {
                    let mut request = self.agent.get(page);
                    for (name, value) in &self.headers {
                        request = request.header(*name, value);
                    }
                    request.config().timeout_global(Some(left)).build().call()
                }
            };
            let page = match json(response) {
                // The engine says so while it is busy; the same request again.
                Err(ureq::Error::StatusCode(503)) => {
                    std::thread::sleep(Duration::from_millis(50).min(left));
                    continue;
                }
                Err(error) => return Err(failure(&error)),
                Ok(page) => page,
            };
            if !page.is_object() {
                return Err(ExecuteError::Protocol("a page is not an object"));
            }
            self.next = None;
            if let Some(next) = page.get("nextUri").and_then(Value::as_str) {
                // A page is asked of the origin that was configured, with the
                // credential, and of no other.
                if !next.starts_with(&format!("{}/", self.connection.origin())) {
                    return Err(ExecuteError::Protocol(
                        "the next page is not on the configured origin",
                    ));
                }
                self.next = Some(next.to_owned());
            }
            if let Some(error) = page.get("error").filter(|error| !error.is_null()) {
                return Err(ExecuteError::Engine {
                    name: error_name(error),
                });
            }
            if let Some(described) = page.get("columns").and_then(Value::as_array) {
                let names: Option<Vec<String>> = described
                    .iter()
                    .map(|column| Some(column.get("name")?.as_str()?.to_owned()))
                    .collect();
                let names = names.ok_or(ExecuteError::Protocol("a column without a name"))?;
                if columns.as_ref().is_some_and(|known| *known != names) {
                    return Err(ExecuteError::Protocol("the columns changed between pages"));
                }
                columns = Some(names);
            }
            if let Some(data) = page.get("data").and_then(Value::as_array) {
                for row in data {
                    let cells = row
                        .as_array()
                        .ok_or(ExecuteError::Protocol("a row is not a list"))?;
                    rows.push(cells.clone());
                }
                if rows.len() > max_rows {
                    return Err(ExecuteError::TooLarge);
                }
            }
            if self.next.is_none() {
                let columns = columns.ok_or(ExecuteError::Protocol("no columns"))?;
                return Ok(Rows { columns, rows });
            }
        }
    }
}

pub(crate) fn execute(
    connection: &Connection,
    compiled: &Compiled,
    max_rows: usize,
) -> Result<Rows, ExecuteError> {
    let mut headers = vec![
        ("X-Presto-User", connection.user().to_owned()),
        ("X-Presto-Source", "ppcube".to_owned()),
        ("X-Presto-Time-Zone", "UTC".to_owned()),
        ("Content-Type", "text/plain; charset=utf-8".to_owned()),
    ];
    if let Some(catalog) = connection.catalog() {
        headers.push(("X-Presto-Catalog", catalog.to_owned()));
    }
    if let Some(schema) = connection.schema() {
        headers.push(("X-Presto-Schema", schema.to_owned()));
    }
    if !compiled.session_properties.is_empty() {
        // What the kernel says its SQL needs, and nothing of the caller's.
        let mut properties: Vec<String> = compiled
            .session_properties
            .iter()
            .map(|property| format!("{}={}", property.name, form_encoded(&property.value)))
            .collect();
        properties.sort();
        headers.push(("X-Presto-Session", properties.join(",")));
    }
    if let Some(authorization) = authorization(connection) {
        headers.push(("Authorization", authorization));
    }
    let statement = if compiled.parameters.is_empty() {
        compiled.sql.clone()
    } else {
        let literals: Result<Vec<String>, ExecuteError> =
            compiled.parameters.iter().map(literal).collect();
        headers.push((
            "X-Presto-Prepared-Statement",
            format!("{PREPARED}={}", form_encoded(&compiled.sql)),
        ));
        format!("EXECUTE {PREPARED} USING {}", literals?.join(", "))
    };
    let mut run = Run {
        connection,
        agent: agent(),
        headers,
        deadline: Instant::now() + connection.timeout(),
        next: None,
    };
    let result = run.pages(&statement, max_rows);
    if result.is_err() {
        // A statement left behind keeps running; it is told to stop, once,
        // and whatever comes of that changes nothing.
        if let Some(page) = &run.next {
            let mut request = run.agent.delete(page);
            for (name, value) in &run.headers {
                request = request.header(*name, value);
            }
            let _ = request
                .config()
                .timeout_global(Some(Duration::from_secs(2)))
                .build()
                .call();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::form_encoded;

    #[test]
    fn form_encoding_keeps_names_and_escapes_the_rest() {
        assert_eq!(form_encoded("SELECT a_b.c-1~"), "SELECT+a_b.c-1~");
        assert_eq!(
            form_encoded("x = ? AND y <> 'é'\n"),
            "x+%3D+%3F+AND+y+%3C%3E+%27%C3%A9%27%0A"
        );
        assert_eq!(form_encoded("50%+"), "50%25%2B");
    }
}
