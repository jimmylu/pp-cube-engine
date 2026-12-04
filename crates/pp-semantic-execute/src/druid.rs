//! Druid, by its SQL endpoint: one request, one answer.

use std::time::Instant;

use pp_cube_compile::{Compiled, Parameter};
use serde_json::{json, Map, Value};

use crate::config::Connection;
use crate::http::{agent, authorization, failure, json as answer, remaining};
use crate::{ExecuteError, Rows};

/// A value as the endpoint takes it, apart from the statement.
fn parameter(parameter: &Parameter) -> Result<Value, ExecuteError> {
    Ok(match parameter {
        Parameter::Text(text) => json!({ "type": "VARCHAR", "value": text }),
        Parameter::Bool(value) => json!({ "type": "BOOLEAN", "value": value }),
        Parameter::Number(number) if number.is_finite() => {
            json!({ "type": "DOUBLE", "value": number })
        }
        Parameter::Number(_) => return Err(ExecuteError::Parameter("a number that is not finite")),
        Parameter::Null => json!({ "type": "VARCHAR", "value": null }),
    })
}

pub(crate) fn execute(
    connection: &Connection,
    compiled: &Compiled,
    max_rows: usize,
) -> Result<Rows, ExecuteError> {
    let deadline = Instant::now() + connection.timeout();
    // What the kernel says its SQL needs, as the query's context.
    let context: Map<String, Value> = compiled
        .session_properties
        .iter()
        .map(|property| (property.name.clone(), Value::String(property.value.clone())))
        .collect();
    let mut body = json!({
        "query": compiled.sql,
        "resultFormat": "array",
        "header": true,
        "context": context,
    });
    if !compiled.parameters.is_empty() {
        let parameters: Result<Vec<Value>, ExecuteError> =
            compiled.parameters.iter().map(parameter).collect();
        body["parameters"] = Value::Array(parameters?);
    }
    let mut request = agent()
        .post(format!("{}/druid/v2/sql", connection.origin()))
        .header("Content-Type", "application/json");
    if let Some(authorization) = authorization(connection) {
        request = request.header("Authorization", authorization);
    }
    let response = request
        .config()
        .timeout_global(Some(remaining(deadline)?))
        .build()
        .send(body.to_string());
    let result = answer(response).map_err(|error| failure(&error))?;
    let lines = result
        .as_array()
        .ok_or(ExecuteError::Protocol("the answer is not a list of rows"))?;
    let (header, data) = lines
        .split_first()
        .ok_or(ExecuteError::Protocol("no header row"))?;
    let columns: Option<Vec<String>> = header
        .as_array()
        .ok_or(ExecuteError::Protocol("the header is not a list"))?
        .iter()
        .map(|name| Some(name.as_str()?.to_owned()))
        .collect();
    let columns = columns.ok_or(ExecuteError::Protocol("a column without a name"))?;
    if data.len() > max_rows {
        return Err(ExecuteError::TooLarge);
    }
    let mut rows = Vec::with_capacity(data.len());
    for row in data {
        let cells = row
            .as_array()
            .ok_or(ExecuteError::Protocol("a row is not a list"))?;
        rows.push(cells.clone());
    }
    Ok(Rows { columns, rows })
}
