//! The service's calls, with a stand-in for the engine and no network.

use std::sync::{mpsc, Arc, Mutex};

use pp_cube_compile::{Compiled, DialectId};
use pp_semantic_compute::Engines;
use pp_semantic_execute::{ExecuteError, Rows};
use pp_semantic_service::grpc::wire::{
    self, cell::Value as Cell, metric_service_server::MetricService, ColumnKind, FailureKind,
    RefusalCode,
};
use pp_semantic_service::grpc::{Access, Service};
use pp_semantic_service::Releases;
use serde_json::{json, Value};
use tonic::{Code, Request};

mod support;
use support::{assets, Scratch, LINE, VERSION};

type Answering = dyn Fn(&Compiled) -> Result<Rows, ExecuteError> + Send + Sync;

/// An engine that answers what a test tells it to and counts what it was asked.
struct StandIn {
    answer: Box<Answering>,
    asked: Mutex<Vec<String>>,
}

impl StandIn {
    fn new(
        answer: impl Fn(&Compiled) -> Result<Rows, ExecuteError> + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(StandIn {
            answer: Box::new(answer),
            asked: Mutex::new(Vec::new()),
        })
    }
}

impl Engines for StandIn {
    fn dialect(&self, data_source: &str) -> Option<DialectId> {
        (data_source == "warehouse").then_some(DialectId::Presto)
    }

    fn run(
        &self,
        data_source: &str,
        compiled: &Compiled,
        _max_rows: usize,
    ) -> Result<Rows, ExecuteError> {
        self.asked.lock().unwrap().push(data_source.to_owned());
        (self.answer)(compiled)
    }
}

/// Paid by line as Presto would answer it.
fn by_line(compiled: &Compiled) -> Result<Rows, ExecuteError> {
    let alias = |member: &str| {
        compiled
            .columns
            .iter()
            .find(|column| column.member == member)
            .unwrap()
            .alias
            .clone()
    };
    Ok(Rows {
        columns: vec![
            alias("paid_claims.m_paid"),
            alias("paid_claims.line_of_business"),
        ],
        rows: serde_json::from_value(json!([
            ["3400.00", "LIABILITY"],
            [5450, "MOTOR"],
            [null, null]
        ]))
        .unwrap(),
    })
}

fn release(version: &str) -> Option<wire::Release> {
    Some(wire::Release {
        business_line: LINE.to_owned(),
        version: version.to_owned(),
    })
}

fn asked(query: Value) -> Request<wire::QueryRequest> {
    Request::new(wire::QueryRequest {
        release: release(VERSION),
        query_json: query.to_string(),
        request_id: "r-1".to_owned(),
    })
}

fn service(scratch: &Scratch, engine: Arc<StandIn>) -> Service {
    Service::new(Arc::new(Releases::new(scratch.repository(), 8)), engine, 4)
}

const PAID_BY_LINE: &str = r#"{"metric":"paid_losses","dimensions":["loss_line"]}"#;

fn paid_by_line() -> Value {
    serde_json::from_str(PAID_BY_LINE).unwrap()
}

// scenario: P2-SVC-001
#[tokio::test]
async fn compute_answers_with_rows_by_id_and_the_basis() {
    let scratch = Scratch::released(&assets());
    let engine = StandIn::new(by_line);
    let service = service(&scratch, Arc::clone(&engine));

    let response = service
        .compute(asked(paid_by_line()))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::compute_response::Result::Answer(answer)) = response.result else {
        panic!("{response:?}");
    };
    let columns: Vec<(&str, ColumnKind)> = answer
        .columns
        .iter()
        .map(|column| (column.id.as_str(), column.kind()))
        .collect();
    assert_eq!(
        columns,
        [
            ("loss_line", ColumnKind::Dimension),
            ("paid_losses", ColumnKind::Metric)
        ]
    );
    // A decimal the engine wrote as text is a number; nothing is `null`.
    let cells: Vec<Vec<Cell>> = answer
        .rows
        .iter()
        .map(|row| {
            row.cells
                .iter()
                .map(|cell| cell.value.clone().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(
        cells,
        [
            vec![Cell::Text("LIABILITY".to_owned()), Cell::Number(3400.0)],
            vec![Cell::Text("MOTOR".to_owned()), Cell::Number(5450.0)],
            vec![Cell::Null(wire::Null {}), Cell::Null(wire::Null {})],
        ]
    );
    // The basis is the document of the library, whole.
    let basis: Value = serde_json::from_str(&answer.basis_json).unwrap();
    assert_eq!(basis["release"]["line"], LINE);
    assert_eq!(basis["release"]["version"], VERSION);
    assert_eq!(basis["implementation"]["technical_metric"], "m_paid");
    assert_eq!(basis["considered"][0]["outcome"], "chosen");
    assert_eq!(basis["query"], paid_by_line());
    assert_eq!(basis["statement"]["engine"], "presto");
    assert_eq!(*engine.asked.lock().unwrap(), ["warehouse"]);

    // By time: a column of time, in one form.
    let monthly = StandIn::new(|compiled| {
        Ok(Rows {
            columns: compiled
                .columns
                .iter()
                .map(|column| column.alias.clone())
                .collect(),
            rows: compiled
                .columns
                .iter()
                .map(|column| {
                    if column.member.ends_with("paid_at") {
                        json!("2026-01-01 00:00:00.000")
                    } else {
                        json!(500)
                    }
                })
                .collect::<Vec<Value>>()
                .chunks(compiled.columns.len())
                .map(<[Value]>::to_vec)
                .collect(),
        })
    });
    let response = service_with(&scratch, monthly)
        .compute(asked(json!({
            "metric": "paid_losses",
            "time": { "from": "2026-01-01", "to": "2026-01-31", "granularity": "month" },
        })))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::compute_response::Result::Answer(answer)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(answer.columns[0].kind(), ColumnKind::Time);
    assert_eq!(
        answer.rows[0].cells[0].value,
        Some(Cell::Text("2026-01-01T00:00:00".to_owned()))
    );
}

fn service_with(scratch: &Scratch, engine: Arc<StandIn>) -> Service {
    service(scratch, engine)
}

// scenario: P2-SVC-002
#[tokio::test]
async fn a_refusal_and_a_failure_are_told_apart_and_carry_nothing_of_the_engine() {
    let scratch = Scratch::released(&assets());
    let never = || StandIn::new(|_| panic!("nothing is asked"));

    // A query that cannot be answered is refused, with the code and the place.
    for (query, code, at) in [
        ("{", RefusalCode::InvalidQuery, None),
        (
            r#"{"metric":"no_such"}"#,
            RefusalCode::UnknownMetric,
            Some("metric"),
        ),
        (
            r#"{"metric":"paid_losses","dimensions":["no_such"]}"#,
            RefusalCode::UnknownDimension,
            Some("dimensions[0]"),
        ),
        (
            r#"{"metric":"paid_losses","dimensions":["payment_date"]}"#,
            RefusalCode::TimeDimension,
            Some("dimensions[0]"),
        ),
        (
            r#"{"metric":"paid_losses","implementation":"m_paid_ytd"}"#,
            RefusalCode::UnknownImplementation,
            Some("implementation"),
        ),
        (
            r#"{"metric":"paid_year_to_date"}"#,
            RefusalCode::NoImplementation,
            None,
        ),
    ] {
        let request = Request::new(wire::QueryRequest {
            release: release(VERSION),
            query_json: query.to_owned(),
            request_id: String::new(),
        });
        let response = service(&scratch, never())
            .compute(request)
            .await
            .unwrap()
            .into_inner();
        let Some(wire::compute_response::Result::Refusal(refusal)) = response.result else {
            panic!("{query}: {response:?}");
        };
        assert_eq!(
            (refusal.code(), refusal.at.as_deref()),
            (code, at),
            "{query}"
        );
        // Where no implementation fits, each says why.
        assert_eq!(
            refusal.considered_json.is_some(),
            code == RefusalCode::NoImplementation
        );
        if let Some(considered) = &refusal.considered_json {
            let considered: Value = serde_json::from_str(considered).unwrap();
            assert_eq!(considered[0]["reasons"][0]["code"], "period_required");
        }
    }

    // A step that fails is a failure of that step.
    let failed = |service: Service, version: &'static str| async move {
        let request = Request::new(wire::QueryRequest {
            release: release(version),
            query_json: PAID_BY_LINE.to_owned(),
            request_id: String::new(),
        });
        let response = service.compute(request).await.unwrap().into_inner();
        match response.result {
            Some(wire::compute_response::Result::Failure(failure)) => failure,
            other => panic!("{other:?}"),
        }
    };
    let failure = failed(service(&scratch, never()), "v9").await;
    assert_eq!(failure.kind(), FailureKind::Release);
    assert!(
        failure
            .message
            .contains("`claims/v9` has no model manifest"),
        "{}",
        failure.message
    );
    // A name that would leave the repository is a release that is not there.
    let failure = failed(service(&scratch, never()), "../v1").await;
    assert_eq!(failure.kind(), FailureKind::Release);
    assert!(
        failure
            .message
            .ends_with("is not a name a release can have"),
        "{}",
        failure.message
    );

    for (error, what) in [
        (ExecuteError::Unreachable, "the engine could not be reached"),
        (ExecuteError::Timeout, "the engine did not answer in time"),
        (
            ExecuteError::Engine {
                name: Some("SYNTAX_ERROR".to_owned()),
            },
            "SYNTAX_ERROR",
        ),
    ] {
        let engine = StandIn::new(move |_| Err(error.clone()));
        let failure = failed(service(&scratch, engine), VERSION).await;
        assert_eq!(failure.kind(), FailureKind::Execute);
        assert!(failure.message.contains(what), "{}", failure.message);
        assert!(
            !failure.message.to_lowercase().contains("select"),
            "{}",
            failure.message
        );
    }
    let short = StandIn::new(|_| {
        Ok(Rows {
            columns: vec!["x".to_owned()],
            rows: vec![],
        })
    });
    assert_eq!(
        failed(service(&scratch, short), VERSION).await.kind(),
        FailureKind::Answer
    );

    // A data source the service has no connection for.
    struct Nowhere;
    impl Engines for Nowhere {
        fn dialect(&self, _: &str) -> Option<DialectId> {
            None
        }
        fn run(&self, _: &str, _: &Compiled, _: usize) -> Result<Rows, ExecuteError> {
            panic!("nothing is asked")
        }
    }
    let nowhere = Service::new(
        Arc::new(Releases::new(scratch.repository(), 8)),
        Arc::new(Nowhere),
        4,
    );
    assert_eq!(
        failed(nowhere, VERSION).await.kind(),
        FailureKind::NoConnection
    );

    // A request without a release is not a request.
    let request = Request::new(wire::QueryRequest {
        release: None,
        query_json: PAID_BY_LINE.to_owned(),
        request_id: String::new(),
    });
    let status = service(&scratch, never())
        .compute(request)
        .await
        .unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
}

// scenario: P2-SVC-003
#[tokio::test]
async fn check_and_the_definitions_reach_no_engine() {
    let scratch = Scratch::released(&assets());
    let service = service(&scratch, StandIn::new(|_| panic!("nothing is asked")));

    let response = service
        .check(asked(paid_by_line()))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::check_response::Result::PlanJson(plan)) = response.result else {
        panic!("{response:?}");
    };
    let plan: Value = serde_json::from_str(&plan).unwrap();
    assert_eq!(plan["implementation"]["technical_metric"], "m_paid");
    assert_eq!(plan["query"]["measures"], json!(["paid_claims.m_paid"]));
    assert_eq!(plan["columns"][0]["id"], "loss_line");
    let response = service
        .check(asked(json!({ "metric": "paid_year_to_date" })))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::check_response::Result::Refusal(refusal)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(refusal.code(), RefusalCode::NoImplementation);
    let mut elsewhere = asked(paid_by_line()).into_inner();
    elsewhere.release = release("v9");
    let response = service
        .check(Request::new(elsewhere))
        .await
        .unwrap()
        .into_inner();
    assert!(matches!(
        response.result,
        Some(wire::check_response::Result::Failure(failure)) if failure.kind() == FailureKind::Release
    ));

    // The metrics of the release, by id, each with its implementations in
    // the order they are tried.
    let response = service
        .list_metrics(Request::new(wire::ListMetricsRequest {
            release: release(VERSION),
        }))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::list_metrics_response::Result::Metrics(metrics)) = response.result else {
        panic!("{response:?}");
    };
    let ids: Vec<&str> = metrics
        .metrics
        .iter()
        .map(|metric| metric.id.as_str())
        .collect();
    assert_eq!(ids.len(), 10);
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]), "{ids:?}");
    let paid = metrics
        .metrics
        .iter()
        .find(|metric| metric.id == "paid_losses")
        .unwrap();
    assert_eq!(
        (paid.version, paid.implementations.as_slice()),
        (1, &["m_paid".to_owned()][..])
    );
    assert!(!paid.name.is_empty());

    // One metric, with what each implementation computes.
    let get = |metric: &str| {
        service.get_metric(Request::new(wire::GetMetricRequest {
            release: release(VERSION),
            metric: metric.to_owned(),
        }))
    };
    let Some(wire::get_metric_response::Result::MetricJson(metric)) =
        get("indemnity_severity").await.unwrap().into_inner().result
    else {
        panic!("no metric");
    };
    let metric: Value = serde_json::from_str(&metric).unwrap();
    assert_eq!(metric["id"], "indemnity_severity");
    let implementation = &metric["implementations"][0];
    assert_eq!(implementation["technical_metric"], "m_indemnity_severity");
    assert!(
        implementation["definition"]
            .as_str()
            .unwrap()
            .contains("payment_kind equals INDEMNITY"),
        "{implementation}"
    );
    assert_eq!(implementation["role"], "primary");
    assert!(implementation["dimensions"]["loss_line"].is_string());
    let Some(wire::get_metric_response::Result::Refusal(refusal)) =
        get("no_such").await.unwrap().into_inner().result
    else {
        panic!("no refusal");
    };
    assert_eq!(
        (refusal.code(), refusal.at.as_deref()),
        (RefusalCode::UnknownMetric, Some("metric"))
    );
}

// scenario: P2-SVC-004
#[tokio::test]
async fn a_token_is_required_where_one_is_set_and_no_more_is_computed_than_allowed() {
    let scratch = Scratch::released(&assets());
    let token = "a-token-of-sixteen-or-more";
    assert!(Access::new(Some("short")).is_err());
    assert!(Access::new(Some("with a space in it, long")).is_err());

    // Every call needs the token; none of them says which part was wrong.
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let logged = Arc::clone(&lines);
    let guarded = service(&scratch, StandIn::new(by_line))
        .with_access(Access::new(Some(token)).unwrap())
        .with_log(move |line| logged.lock().unwrap().push(line));
    for header in [
        None,
        Some("Bearer wrong-token-of-enough-length"),
        Some(token),
        Some("bearer a-token-of-sixteen-or-more"),
    ] {
        let mut request = asked(paid_by_line());
        if let Some(header) = header {
            request
                .metadata_mut()
                .insert("authorization", header.parse().unwrap());
        }
        let status = guarded.compute(request).await.unwrap_err();
        assert_eq!(status.code(), Code::Unauthenticated, "{header:?}");
        assert_eq!(status.message(), "a valid bearer token is required");
    }
    let with_token = |request: &mut tonic::metadata::MetadataMap| {
        request.insert("authorization", format!("Bearer {token}").parse().unwrap());
    };
    let mut list = Request::new(wire::ListMetricsRequest {
        release: release(VERSION),
    });
    assert_eq!(
        guarded
            .list_metrics(Request::new(wire::ListMetricsRequest {
                release: release(VERSION)
            }))
            .await
            .unwrap_err()
            .code(),
        Code::Unauthenticated
    );
    with_token(list.metadata_mut());
    guarded.list_metrics(list).await.unwrap();
    let mut request = asked(paid_by_line());
    with_token(request.metadata_mut());
    guarded.compute(request).await.unwrap();

    // One line a request that was admitted: the call, the release, the
    // outcome. Not the query, and not what a caller wrote that is no name.
    let mut odd = asked(json!({ "metric": "no_such" })).into_inner();
    odd.request_id = "a request id\nwith a line break".to_owned();
    let mut odd = Request::new(odd);
    with_token(odd.metadata_mut());
    guarded.compute(odd).await.unwrap();
    let lines: Vec<Value> = lines
        .lock()
        .unwrap()
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let told: Vec<(&str, &str, &str)> = lines
        .iter()
        .map(|line| {
            (
                line["rpc"].as_str().unwrap(),
                line["outcome"].as_str().unwrap(),
                line["request_id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            ("ListMetrics", "ok", ""),
            ("Compute", "ok", "r-1"),
            ("Compute", "refused", "")
        ]
    );
    assert_eq!(lines[1]["business_line"], LINE);
    assert_eq!(lines[1]["version"], VERSION);
    assert!(lines
        .iter()
        .all(|line| !line.to_string().contains("paid_losses")));

    // One computation at a time here: while one waits for its engine, the
    // next is turned away at once, and is admitted when the first is done.
    let (entered, waiting) = mpsc::channel::<()>();
    let (go, gate) = mpsc::channel::<()>();
    let (entered, gate) = (Mutex::new(entered), Mutex::new(gate));
    let slow = StandIn::new(move |compiled| {
        // Only the first computation is waited for by the test.
        let _ = entered.lock().unwrap().send(());
        gate.lock().unwrap().recv().unwrap();
        by_line(compiled)
    });
    let one = Arc::new(Service::new(
        Arc::new(Releases::new(scratch.repository(), 8)),
        slow,
        1,
    ));
    let first = {
        let one = Arc::clone(&one);
        tokio::spawn(async move { one.compute(asked(paid_by_line())).await })
    };
    tokio::task::spawn_blocking(move || waiting.recv().unwrap())
        .await
        .unwrap();
    let status = one.compute(asked(paid_by_line())).await.unwrap_err();
    assert_eq!(status.code(), Code::ResourceExhausted);
    // What needs no engine is still answered.
    one.check(asked(paid_by_line())).await.unwrap();
    go.send(()).unwrap();
    first.await.unwrap().unwrap();
    go.send(()).unwrap();
    one.compute(asked(paid_by_line())).await.unwrap();
}

// scenario: P2-SVC-005
#[test]
fn releases_are_opened_once_and_kept_up_to_a_number() {
    let scratch = Scratch::released(&assets());
    scratch.release("v2", &assets());
    scratch.release("v3", &assets());
    let releases = Releases::new(scratch.repository(), 2);
    assert!(releases.is_empty());

    let first = releases.get(LINE, VERSION).unwrap();
    // Opened once: the same value again, also after its files are gone.
    std::fs::remove_file(scratch.path("claims/models/v1/manifest.json")).unwrap();
    assert!(Arc::ptr_eq(&first, &releases.get(LINE, VERSION).unwrap()));
    releases.get(LINE, "v2").unwrap();
    assert_eq!(releases.len(), 2);
    // A third makes the one opened first go; asked for again, it is read
    // again, and is not there any more.
    releases.get(LINE, "v3").unwrap();
    assert_eq!(releases.len(), 2);
    assert!(releases.get(LINE, VERSION).is_err());
    // What cannot be opened is not kept, and is found once it is complete.
    assert_eq!(releases.len(), 2);
    assert!(releases.get(LINE, "v4").is_err());
    scratch.release("v4", &assets());
    releases.get(LINE, "v4").unwrap();
}
