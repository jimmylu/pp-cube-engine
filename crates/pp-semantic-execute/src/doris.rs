//! Doris, by MySQL's protocol: one prepared statement, executed once.
//!
//! The SQL travels as the kernel wrote it, with its placeholders, and is
//! prepared on the server; the values follow apart from it. No value is
//! written into the text of a statement.

use std::time::Duration;

use mysql_async::prelude::Queryable;
use mysql_async::{Conn, OptsBuilder, Params, SslOpts, Value as Sent};
use pp_cube_compile::{Compiled, Parameter};
use serde_json::Value;

use crate::config::Connection;
use crate::{ExecuteError, Rows};

/// The query port of a frontend, when the URL names none.
const PORT: u16 = 9030;

/// A value as the prepared protocol takes it.
fn parameter(parameter: &Parameter) -> Result<Sent, ExecuteError> {
    Ok(match parameter {
        Parameter::Text(text) => Sent::Bytes(text.clone().into_bytes()),
        Parameter::Bool(value) => Sent::Int(i64::from(*value)),
        // A whole number goes as one, so that it compares with a whole
        // column as it would written in SQL.
        Parameter::Number(number)
            if number.fract() == 0.0 && number.abs() < 9_007_199_254_740_992.0 =>
        {
            #[allow(clippy::cast_possible_truncation)]
            Sent::Int(*number as i64)
        }
        Parameter::Number(number) if number.is_finite() => Sent::Double(*number),
        Parameter::Number(_) => return Err(ExecuteError::Parameter("a number that is not finite")),
        Parameter::Null => Sent::NULL,
    })
}

/// A cell as JSON. What the engine gives as bytes is text here: names, and
/// also an exact decimal, which a float would not hold.
fn cell(value: Sent) -> Value {
    match value {
        Sent::NULL => Value::Null,
        Sent::Bytes(bytes) => Value::String(String::from_utf8_lossy(&bytes).into_owned()),
        Sent::Int(number) => number.into(),
        Sent::UInt(number) => number.into(),
        Sent::Float(number) => {
            serde_json::Number::from_f64(f64::from(number)).map_or(Value::Null, Value::Number)
        }
        Sent::Double(number) => {
            serde_json::Number::from_f64(number).map_or(Value::Null, Value::Number)
        }
        // A day and a time of day, as the engine writes them in text.
        Sent::Date(year, month, day, hour, minute, second, micros) => Value::String(format!(
            "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}.{micros:06}"
        )),
        Sent::Time(negative, days, hours, minutes, seconds, micros) => Value::String(format!(
            "{}{:02}:{minutes:02}:{seconds:02}.{micros:06}",
            if negative { "-" } else { "" },
            u32::from(hours) + days * 24
        )),
    }
}

/// The kind of a failure, and nothing the server or the driver wrote.
fn failure(error: &mysql_async::Error) -> ExecuteError {
    use mysql_async::{Error, IoError};
    match error {
        // The number and the state are the protocol's own categories.
        Error::Server(server) => ExecuteError::Engine {
            name: Some(format!("{} {}", server.code, server.state)),
        },
        Error::Io(IoError::Io(_)) => ExecuteError::Unreachable,
        Error::Io(_) => ExecuteError::Protocol("the encrypted connection could not be made"),
        Error::Driver(_) => ExecuteError::Protocol("the driver could not go on"),
        Error::Url(_) | Error::Other(_) => ExecuteError::Protocol("the connection is not usable"),
    }
}

fn options(connection: &Connection) -> Result<OptsBuilder, ExecuteError> {
    let unusable = ExecuteError::Protocol("the URL of the connection is not usable");
    let uri: ureq::http::Uri = connection.origin().parse().map_err(|_| unusable.clone())?;
    let host = uri.host().ok_or(unusable)?;
    // An address of the newer kind is written in brackets in a URL.
    let host = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned();
    let mut options = OptsBuilder::default()
        .ip_or_hostname(host)
        .tcp_port(uri.port_u16().unwrap_or(PORT))
        .user(Some(connection.user().to_owned()))
        .pass(connection.secret().map(str::to_owned))
        // One statement a connection: nothing to keep between them.
        .stmt_cache_size(0)
        .prefer_socket(false);
    // Tables are named in full in what the kernel compiles; a database to
    // start in is for the engine's own checks of access.
    let database = match (connection.catalog(), connection.schema()) {
        (Some(catalog), Some(schema)) => Some(format!("{catalog}.{schema}")),
        (None, Some(schema)) => Some(schema.to_owned()),
        (_, None) => None,
    };
    options = options.db_name(database);
    if uri.scheme_str() == Some("mysqls") {
        let mut tls = SslOpts::default();
        if let Some(path) = connection.ca_file() {
            tls = tls
                .with_root_certs(vec![std::path::PathBuf::from(path).into()])
                .with_disable_built_in_roots(true);
        }
        options = options.ssl_opts(Some(tls));
    }
    Ok(options)
}

async fn asked(
    options: OptsBuilder,
    compiled: &Compiled,
    parameters: Vec<Sent>,
    max_rows: usize,
) -> Result<Rows, ExecuteError> {
    let mut connection = Conn::new(options).await.map_err(|error| failure(&error))?;
    let parameters = if parameters.is_empty() {
        Params::Empty
    } else {
        Params::Positional(parameters)
    };
    let outcome = async {
        let mut result = connection
            .exec_iter(compiled.sql.as_str(), parameters)
            .await
            .map_err(|error| failure(&error))?;
        let columns: Vec<String> = result
            .columns_ref()
            .iter()
            .map(|column| column.name_str().into_owned())
            .collect();
        let mut rows = Vec::new();
        while let Some(row) = result.next().await.map_err(|error| failure(&error))? {
            if rows.len() == max_rows {
                return Err(ExecuteError::TooLarge);
            }
            rows.push(row.unwrap().into_iter().map(cell).collect());
        }
        Ok(Rows { columns, rows })
    }
    .await;
    // Leaving without a word is no failure of the statement.
    let _ = connection.disconnect().await;
    outcome
}

pub(crate) fn execute(
    connection: &Connection,
    compiled: &Compiled,
    max_rows: usize,
) -> Result<Rows, ExecuteError> {
    if !compiled.session_properties.is_empty() {
        // The dialect asks for none today. One that appeared would have to
        // be set before the statement, and is not passed over in silence.
        return Err(ExecuteError::Protocol(
            "session properties are not set on Doris",
        ));
    }
    let parameters: Result<Vec<Sent>, ExecuteError> =
        compiled.parameters.iter().map(parameter).collect();
    let parameters = parameters?;
    let options = options(connection)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| ExecuteError::Protocol("no runtime for the client"))?;
    let timeout: Duration = connection.timeout();
    runtime.block_on(async {
        match tokio::time::timeout(timeout, asked(options, compiled, parameters, max_rows)).await {
            Ok(outcome) => outcome,
            Err(_) => Err(ExecuteError::Timeout),
        }
    })
}
