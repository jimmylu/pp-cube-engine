//! Statements against stand-in engines: what is sent, what is made of the
//! answer, and what an error says.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pp_cube_compile::{Compiled, DialectId, Parameter, SessionProperty};
use pp_semantic_execute::{execute, Connection, Connections, Engine, ExecuteError};
use serde_json::{json, Value};

/// `checker:s3cr3t` as a Basic credential.
const AUTHORIZATION: &str = "Basic Y2hlY2tlcjpzM2NyM3Q=";

#[derive(Debug, Clone)]
struct Request {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
    body: String,
}

/// A stand-in engine: it answers one request with each scripted answer, in
/// order, and records what it was asked. `{origin}` in an answer is its own.
struct Server {
    origin: String,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl Server {
    fn start(script: Vec<(u16, String)>) -> Self {
        Self::slow(script, Duration::ZERO)
    }

    fn slow(script: Vec<(u16, String)>, delay: Duration) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (seen, own) = (Arc::clone(&requests), origin.clone());
        std::thread::spawn(move || {
            for (status, body) in script {
                let Ok((stream, _)) = listener.accept() else {
                    return;
                };
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let mut parts = line.split_whitespace();
                let (method, path) = (
                    parts.next().unwrap_or_default().to_owned(),
                    parts.next().unwrap_or_default().to_owned(),
                );
                let mut headers = BTreeMap::new();
                loop {
                    let mut header = String::new();
                    reader.read_line(&mut header).unwrap();
                    let Some((name, value)) = header.trim_end().split_once(':') else {
                        break;
                    };
                    headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
                }
                let length = headers
                    .get("content-length")
                    .and_then(|length| length.parse().ok())
                    .unwrap_or(0);
                let mut sent = vec![0; length];
                reader.read_exact(&mut sent).unwrap();
                seen.lock().unwrap().push(Request {
                    method,
                    path,
                    headers,
                    body: String::from_utf8(sent).unwrap(),
                });
                std::thread::sleep(delay);
                let body = body.replace("{origin}", &own);
                let answer = format!(
                    "HTTP/1.1 {status} Answer\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let mut stream = reader.into_inner();
                let _ = stream.write_all(answer.as_bytes());
            }
        });
        Server { origin, requests }
    }

    fn connection(&self, engine: Engine) -> Connection {
        Connection::new(engine, &self.origin, "checker").unwrap()
    }

    fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

fn statement(sql: &str, parameters: Vec<Parameter>, session: &[(&str, &str)]) -> Compiled {
    Compiled {
        columns: Vec::new(),
        used_cubes: Vec::new(),
        fingerprint: [0; 32],
        sql: sql.to_owned(),
        parameters,
        session_properties: session
            .iter()
            .map(|(name, value)| SessionProperty {
                name: (*name).to_owned(),
                value: (*value).to_owned(),
            })
            .collect(),
    }
}

fn form_decoded(text: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        match byte {
            b'+' => bytes.push(b' '),
            b'%' => {
                let hex = [rest.next().unwrap(), rest.next().unwrap()];
                bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).unwrap(), 16).unwrap());
            }
            other => bytes.push(other),
        }
    }
    String::from_utf8(bytes).unwrap()
}

const SQL: &str = "SELECT \"p\".line \"line\", sum(\"p\".paid) \"paid\"\nFROM dw.payments AS \"p\" WHERE \"p\".kind = ? AND 100% <> 'é' GROUP BY 1";

fn every_parameter() -> Vec<Parameter> {
    vec![
        Parameter::Text("O'Neil".to_owned()),
        Parameter::Number(100.0),
        Parameter::Bool(true),
        Parameter::Null,
        Parameter::Number(-0.5),
    ]
}

const CONNECTIONS: &str = "\
data_sources:
  warehouse:
    engine: presto
    url: https://presto.example.internal:8443
    user: ppcube-check
    password_env: PRESTO_SECRET
    catalog: hive
    schema: dw
    timeout_seconds: 30
  events:
    engine: druid
    url: http://127.0.0.1:8888/
    user: checker
    password_file: /run/secrets/druid
  marts:
    engine: doris
    url: http://doris.example.internal:8030
    user: checker
";

fn parsed(text: &str) -> Result<Connections, String> {
    Connections::parse(
        text,
        &|name| (name == "PRESTO_SECRET").then(|| "s3cr3t-in-env".to_owned()),
        &|path| match path {
            "/run/secrets/druid" => Ok("s3cr3t-in-file\n".to_owned()),
            _ => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
        },
    )
    .map_err(|error| error.to_string())
}

// scenario: P1-RUN-001
#[test]
fn a_connection_file_names_engines_and_never_holds_a_secret() {
    let connections = parsed(CONNECTIONS).unwrap();
    assert_eq!(
        connections.data_sources().collect::<Vec<_>>(),
        ["events", "marts", "warehouse"]
    );
    let warehouse = connections.get("warehouse").unwrap();
    assert_eq!(warehouse.engine(), Engine::Presto);
    assert_eq!(warehouse.dialect(), DialectId::Presto);
    assert_eq!(warehouse.origin(), "https://presto.example.internal:8443");
    assert_eq!(warehouse.user(), "ppcube-check");
    assert_eq!(
        (warehouse.catalog(), warehouse.schema()),
        (Some("hive"), Some("dw"))
    );
    assert_eq!(warehouse.timeout(), Duration::from_secs(30));
    let events = connections.get("events").unwrap();
    assert_eq!(
        events.origin(),
        "http://127.0.0.1:8888",
        "an origin, without the last slash"
    );
    assert_eq!(events.timeout(), Duration::from_secs(60));
    assert_eq!(
        connections.get("marts").unwrap().dialect(),
        DialectId::Doris
    );
    assert!(connections.get("nowhere").is_none());

    // A connection that has a secret says that it has one, and not which.
    let shown = format!("{connections:?}");
    assert!(shown.contains("secret: Some(\"set\")"), "{shown}");
    assert!(!shown.contains("s3cr3t"), "{shown}");

    let with = |from: &str, to: &str| {
        assert!(CONNECTIONS.contains(from), "{from}");
        parsed(&CONNECTIONS.replace(from, to)).unwrap_err()
    };
    // A secret written into the file is refused, and not repeated.
    let error = with("password_env: PRESTO_SECRET", "password: hunter2");
    assert!(
        error.contains("data source `warehouse`: a secret is not written in this file"),
        "{error}"
    );
    assert!(!error.contains("hunter2"));
    let cases = [
        (
            "password_env: PRESTO_SECRET",
            "password_env: A\n    password_file: /b",
            "both given",
        ),
        (
            "password_env: PRESTO_SECRET",
            "password_env: OTHER",
            "the environment variable `OTHER` is not set",
        ),
        (
            "password_file: /run/secrets/druid",
            "password_file: /nowhere",
            "the file `/nowhere` could not be read: entity not found",
        ),
        ("catalog: hive", "port: 8443", "not understood"),
        (
            "engine: druid",
            "engine: spark",
            "data source `events`: `spark` is not an engine",
        ),
        (
            "https://presto.example.internal:8443",
            "https://someone:else@presto.example.internal",
            "carries a user",
        ),
        (
            "https://presto.example.internal:8443",
            "https://presto.example.internal/v1",
            "has a path or a query",
        ),
        (
            "https://presto.example.internal:8443",
            "https://presto.example.internal?x=1",
            "has a path or a query",
        ),
        (
            "https://presto.example.internal:8443",
            "ftp://presto.example.internal",
            "is not http or https",
        ),
        (
            "https://presto.example.internal:8443",
            "presto.example.internal:8443",
            "the URL",
        ),
        (
            "https://presto.example.internal:8443",
            "http://presto.example.internal:8080",
            "a secret is sent only over https, or to this host",
        ),
        (
            "timeout_seconds: 30",
            "timeout_seconds: 0",
            "`timeout_seconds` is zero",
        ),
        (
            "user: ppcube-check",
            "user: \"a:b\"",
            "the user is empty, or has a `:`",
        ),
    ];
    for (from, to, expected) in cases {
        let error = with(from, to);
        assert!(error.contains(expected), "{to}: {error}");
        assert!(
            !error.contains("s3cr3t") && !error.contains("someone:else"),
            "{error}"
        );
    }
    assert!(parsed("data_sources: {}")
        .unwrap()
        .data_sources()
        .next()
        .is_none());
    assert!(parsed("- not a file")
        .unwrap_err()
        .contains("not understood"));

    // Without a secret, plain http to another host is a connection like any other.
    assert!(Connection::new(Engine::Druid, "http://druid.example.internal:8888", "u").is_ok());
    let secret_to = |url: &str| {
        Connection::new(Engine::Presto, url, "u")
            .unwrap()
            .with_secret("x")
    };
    for here in [
        "http://localhost:8080",
        "http://127.0.0.1:8080",
        "http://127.8.9.10",
        "http://[::1]:8080",
    ] {
        assert!(secret_to(here).is_ok(), "{here}");
    }
    // A host is this one by what it is, not by how its name begins.
    for elsewhere in [
        "http://127.example.com",
        "http://localhost.example.com:8080",
        "http://10.0.0.1:8080",
        "http://1270.0.0.1",
    ] {
        assert!(secret_to(elsewhere).is_err(), "{elsewhere}");
    }
    assert!(secret_to("https://10.0.0.1:8443").is_ok());
    assert!(Connection::new(Engine::Presto, "https://h", "u")
        .unwrap()
        .with_secret("")
        .is_err());
}

fn page(next: Option<&str>, data: Value) -> String {
    let mut page = json!({
        "id": "q1",
        "columns": [{ "name": "line", "type": "varchar" }, { "name": "paid", "type": "double" }],
        "data": data,
    });
    if let Some(next) = next {
        page["nextUri"] = json!(format!("{{origin}}/v1/statement/q1/{next}"));
    }
    page.to_string()
}

// scenario: P1-RUN-002
#[test]
fn presto_is_given_the_statement_unchanged_and_its_pages_are_followed() {
    // Without parameters: the SQL is the body; the pages are followed to the last.
    let server = Server::start(vec![
        (
            200,
            json!({ "id": "q1", "nextUri": "{origin}/v1/statement/q1/1" }).to_string(),
        ),
        (200, page(Some("2"), json!([["MOTOR", 5450.0]]))),
        (
            200,
            page(None, json!([["PROPERTY", 300.0], ["LIABILITY", null]])),
        ),
    ]);
    let connection = server
        .connection(Engine::Presto)
        .with_catalog("hive")
        .with_schema("dw");
    let compiled = statement(
        SQL,
        Vec::new(),
        &[("offset_clause_enabled", "true"), ("a", "x y")],
    );
    let rows = execute(&connection, &compiled, 10).unwrap();
    assert_eq!(rows.columns, ["line", "paid"]);
    assert_eq!(
        rows.rows,
        [
            vec![json!("MOTOR"), json!(5450.0)],
            vec![json!("PROPERTY"), json!(300.0)],
            vec![json!("LIABILITY"), Value::Null]
        ]
    );
    let requests = server.requests();
    let asked: Vec<(&str, &str)> = requests
        .iter()
        .map(|request| (request.method.as_str(), request.path.as_str()))
        .collect();
    assert_eq!(
        asked,
        [
            ("POST", "/v1/statement"),
            ("GET", "/v1/statement/q1/1"),
            ("GET", "/v1/statement/q1/2")
        ]
    );
    let first = &requests[0];
    assert_eq!(first.body, SQL);
    assert_eq!(first.headers["x-presto-user"], "checker");
    assert_eq!(first.headers["x-presto-catalog"], "hive");
    assert_eq!(first.headers["x-presto-schema"], "dw");
    assert_eq!(
        first.headers["x-presto-session"],
        "a=x+y,offset_clause_enabled=true"
    );
    assert!(!first.headers.contains_key("x-presto-prepared-statement"));
    assert!(!first.headers.contains_key("authorization"));

    // With parameters: the SQL travels as the prepared statement, with its
    // placeholders, and only the values are written into what is executed.
    let server = Server::start(vec![(200, page(None, json!([])))]);
    let connection = server
        .connection(Engine::Presto)
        .with_secret("s3cr3t")
        .unwrap();
    let rows = execute(&connection, &statement(SQL, every_parameter(), &[]), 10).unwrap();
    assert_eq!((rows.columns.len(), rows.rows.len()), (2, 0));
    let request = &server.requests()[0];
    assert_eq!(
        request.body,
        "EXECUTE ppcube USING 'O''Neil', DOUBLE '100.0', TRUE, NULL, DOUBLE '-0.5'"
    );
    let prepared = request.headers["x-presto-prepared-statement"]
        .strip_prefix("ppcube=")
        .unwrap();
    assert_eq!(form_decoded(prepared), SQL);
    assert!(prepared.bytes().all(|b| b.is_ascii_graphic()), "{prepared}");
    assert_eq!(request.headers["authorization"], AUTHORIZATION);
    assert!(!request.headers.contains_key("x-presto-session"));

    // The credential goes with every page.
    let server = Server::start(vec![
        (
            200,
            json!({ "nextUri": "{origin}/v1/statement/q1/1" }).to_string(),
        ),
        (200, page(None, json!([]))),
    ]);
    let connection = server
        .connection(Engine::Presto)
        .with_secret("s3cr3t")
        .unwrap();
    execute(&connection, &statement("SELECT 1", Vec::new(), &[]), 10).unwrap();
    assert!(server
        .requests()
        .iter()
        .all(|request| request.headers["authorization"] == AUTHORIZATION));
}

// scenario: P1-RUN-003
#[test]
fn a_presto_failure_is_a_kind_and_never_the_engines_words() {
    let run = |script: Vec<(u16, String)>, compiled: &Compiled, max_rows: usize| {
        let server = Server::start(script);
        let result = execute(&server.connection(Engine::Presto), compiled, max_rows);
        // The answer to a cancellation may still be on its way.
        std::thread::sleep(Duration::from_millis(100));
        (result, server.requests())
    };
    let plain = statement("SELECT 1", Vec::new(), &[]);

    // The engine's category, not its message.
    let refused = json!({ "error": {
        "message": "line 1:8: Column 'secret_col' cannot be resolved",
        "errorName": "COLUMN_NOT_FOUND", "errorType": "USER_ERROR",
    } });
    let (result, _) = run(vec![(200, refused.to_string())], &plain, 10);
    let error = result.unwrap_err();
    assert_eq!(
        error,
        ExecuteError::Engine {
            name: Some("COLUMN_NOT_FOUND".to_owned())
        }
    );
    assert_eq!(
        error.to_string(),
        "the engine refused the statement: COLUMN_NOT_FOUND"
    );
    let odd = json!({ "error": { "message": "x", "errorName": "see 'secret_col'" } });
    let (result, _) = run(vec![(200, odd.to_string())], &plain, 10);
    assert_eq!(result.unwrap_err(), ExecuteError::Engine { name: None });

    // A next page elsewhere is not asked for, there or here.
    let elsewhere = json!({ "nextUri": "http://203.0.113.9:1/v1/statement/q1/1" });
    let (result, requests) = run(vec![(200, elsewhere.to_string())], &plain, 10);
    assert_eq!(
        result.unwrap_err(),
        ExecuteError::Protocol("the next page is not on the configured origin")
    );
    assert_eq!(requests.len(), 1);
    let prefix = json!({ "nextUri": "{origin}.example.org/v1/statement/q1/1" });
    let (result, _) = run(vec![(200, prefix.to_string())], &plain, 10);
    assert!(
        matches!(result, Err(ExecuteError::Protocol(_))),
        "an origin that only starts alike"
    );

    // Busy is asked again; another status is the failure.
    let (result, requests) = run(
        vec![(503, String::new()), (200, page(None, json!([])))],
        &plain,
        10,
    );
    assert!(result.is_ok());
    assert_eq!(
        requests.iter().map(|r| r.body.as_str()).collect::<Vec<_>>(),
        ["SELECT 1", "SELECT 1"]
    );
    let (result, _) = run(vec![(500, "boom: secret_col".to_owned())], &plain, 10);
    let error = result.unwrap_err();
    assert_eq!(error, ExecuteError::Status(500));
    assert!(!error.to_string().contains("secret_col"));

    // One row too many is an error, and the statement is told to stop.
    let rows = json!([["a", 1], ["b", 2], ["c", 3]]);
    let (result, requests) = run(
        vec![(200, page(Some("1"), rows.clone())), (204, String::new())],
        &plain,
        2,
    );
    assert_eq!(result.unwrap_err(), ExecuteError::TooLarge);
    assert_eq!(
        (requests[1].method.as_str(), requests[1].path.as_str()),
        ("DELETE", "/v1/statement/q1/1")
    );
    let (result, _) = run(vec![(200, page(None, rows))], &plain, 3);
    assert_eq!(result.unwrap().rows.len(), 3, "exactly as many as allowed");

    // An answer that is not the protocol's.
    for (answer, what) in [
        ("[]".to_owned(), "a page is not an object"),
        ("<html>".to_owned(), "a page is not an object"),
        (json!({ "id": "q1" }).to_string(), "no columns"),
        (
            json!({ "columns": [{ "type": "x" }] }).to_string(),
            "a column without a name",
        ),
        (
            json!({ "columns": [{ "name": "a" }], "data": [1] }).to_string(),
            "a row is not a list",
        ),
    ] {
        let (result, _) = run(vec![(200, answer)], &plain, 10);
        assert_eq!(result.unwrap_err(), ExecuteError::Protocol(what));
    }

    // A value that cannot be written is refused before anything is sent.
    for parameter in [
        Parameter::Text("a\0b".to_owned()),
        Parameter::Number(f64::NAN),
        Parameter::Number(f64::INFINITY),
    ] {
        let (result, requests) = run(Vec::new(), &statement("SELECT ?", vec![parameter], &[]), 10);
        assert!(
            matches!(result, Err(ExecuteError::Parameter(_))),
            "{result:?}"
        );
        assert!(requests.is_empty());
    }

    // No answer in time, and no answer at all.
    let server = Server::slow(
        vec![(200, page(None, json!([])))],
        Duration::from_millis(1500),
    );
    let hurried = server
        .connection(Engine::Presto)
        .with_timeout(Duration::from_millis(300));
    assert_eq!(
        execute(&hurried, &plain, 10).unwrap_err(),
        ExecuteError::Timeout
    );
    let closed = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", listener.local_addr().unwrap())
    };
    let nowhere = Connection::new(Engine::Presto, &closed, "checker").unwrap();
    assert_eq!(
        execute(&nowhere, &plain, 10).unwrap_err(),
        ExecuteError::Unreachable
    );
}

// scenario: P1-RUN-004
#[test]
fn druid_is_given_the_statement_its_parameters_and_its_context_apart() {
    let answer = json!([["line", "paid"], ["MOTOR", 5450.0], ["PROPERTY", null]]);
    let server = Server::start(vec![(200, answer.to_string())]);
    let connection = server
        .connection(Engine::Druid)
        .with_secret("s3cr3t")
        .unwrap();
    let compiled = statement(SQL, every_parameter(), &[("sqlOuterLimit", "100")]);
    let rows = execute(&connection, &compiled, 2).unwrap();
    assert_eq!(rows.columns, ["line", "paid"]);
    assert_eq!(
        rows.rows,
        [
            vec![json!("MOTOR"), json!(5450.0)],
            vec![json!("PROPERTY"), Value::Null]
        ]
    );
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(
        (request.method.as_str(), request.path.as_str()),
        ("POST", "/druid/v2/sql")
    );
    assert_eq!(request.headers["content-type"], "application/json");
    assert_eq!(request.headers["authorization"], AUTHORIZATION);
    assert_eq!(
        serde_json::from_str::<Value>(&request.body).unwrap(),
        json!({
            "query": SQL,
            "resultFormat": "array",
            "header": true,
            "context": { "sqlOuterLimit": "100" },
            "parameters": [
                { "type": "VARCHAR", "value": "O'Neil" },
                { "type": "DOUBLE", "value": 100.0 },
                { "type": "BOOLEAN", "value": true },
                { "type": "VARCHAR", "value": null },
                { "type": "DOUBLE", "value": -0.5 },
            ],
        })
    );

    let run = |status: u16, answer: &str, compiled: &Compiled, max_rows: usize| {
        let server = Server::start(vec![(status, answer.to_owned())]);
        let result = execute(&server.connection(Engine::Druid), compiled, max_rows);
        (result, server.requests())
    };
    let plain = statement("SELECT 1", Vec::new(), &[]);
    // No rows is a header and nothing under it; no parameters, no key for them.
    let (result, requests) = run(200, r#"[["line"]]"#, &plain, 0);
    assert_eq!(result.unwrap().rows.len(), 0);
    let sent: Value = serde_json::from_str(&requests[0].body).unwrap();
    assert!(sent.get("parameters").is_none());
    assert_eq!(sent["context"], json!({}));
    assert!(!requests[0].headers.contains_key("authorization"));

    // A refusal is its status; the engine's words stay with the engine.
    let refusal =
        json!({ "error": "SQL parse failed", "errorMessage": "Column 'secret_col' not found" });
    let (result, _) = run(400, &refusal.to_string(), &plain, 10);
    let error = result.unwrap_err();
    assert_eq!(error, ExecuteError::Status(400));
    assert_eq!(error.to_string(), "the engine answered with status 400");
    for (answer, what) in [
        ("{}", "the answer is not a list of rows"),
        ("nonsense", "the answer is not a list of rows"),
        ("[]", "no header row"),
        (r#"["line"]"#, "the header is not a list"),
        ("[[1]]", "a column without a name"),
        (r#"[["line"],"MOTOR"]"#, "a row is not a list"),
    ] {
        let (result, _) = run(200, answer, &plain, 10);
        assert_eq!(
            result.unwrap_err(),
            ExecuteError::Protocol(what),
            "{answer}"
        );
    }
    let (result, _) = run(200, &answer.to_string(), &plain, 1);
    assert_eq!(result.unwrap_err(), ExecuteError::TooLarge);
    let (result, requests) = run(
        200,
        "[]",
        &statement("SELECT ?", vec![Parameter::Number(f64::NAN)], &[]),
        10,
    );
    assert!(matches!(result, Err(ExecuteError::Parameter(_))));
    assert!(requests.is_empty(), "nothing is sent");

    let server = Server::slow(vec![(200, answer.to_string())], Duration::from_millis(1500));
    let hurried = server
        .connection(Engine::Druid)
        .with_timeout(Duration::from_millis(300));
    assert_eq!(
        execute(&hurried, &plain, 10).unwrap_err(),
        ExecuteError::Timeout
    );
}

// scenario: P1-RUN-005
#[test]
fn an_engine_that_is_not_executed_on_says_so_and_is_sent_nothing() {
    let server = Server::start(vec![(200, "[]".to_owned())]);
    let connection = server.connection(Engine::Doris);
    assert_eq!(connection.dialect(), DialectId::Doris);
    let error = execute(&connection, &statement("SELECT 1", Vec::new(), &[]), 10).unwrap_err();
    assert_eq!(error, ExecuteError::Unsupported("Doris".to_owned()));
    assert_eq!(
        error.to_string(),
        "statements are not executed on Doris yet"
    );
    std::thread::sleep(Duration::from_millis(100));
    assert!(server.requests().is_empty());
}
