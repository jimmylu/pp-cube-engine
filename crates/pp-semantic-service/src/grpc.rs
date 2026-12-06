//! The service over gRPC: requests to `pp-semantic-compute`, its results as messages.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use pp_semantic_compute::{compute, Answer, ComputeError, Engines, Snapshot};
use pp_semantic_metric::{parse, plan, ColumnKind, MetricQuery, RefusalCode};
use serde_json::{json, Value};
use tokio::sync::Semaphore;
use tonic::{Request, Response, Status};

use crate::releases::Releases;
use crate::telemetry::Telemetry;

pub mod wire {
    tonic::include_proto!("ppcube.metric.v1");
}
pub mod health {
    tonic::include_proto!("grpc.health.v1");
}

/// The name health probes may ask about, besides the empty name for the whole server.
pub const SERVICE_NAME: &str = "ppcube.metric.v1.MetricService";

/// The bearer token of callers. With none configured every caller is
/// trusted, which is only acceptable on a socket the host controls.
#[derive(Clone, Default)]
pub struct Access {
    token: Option<Vec<u8>>,
}

impl Access {
    /// A token is at least 16 visible ASCII characters.
    pub fn new(token: Option<&str>) -> Result<Self, &'static str> {
        if let Some(token) = token {
            if token.len() < 16 || !token.bytes().all(|b| b.is_ascii_graphic()) {
                return Err("a token is at least 16 visible ASCII characters");
            }
        }
        Ok(Self {
            token: token.map(|token| token.as_bytes().to_vec()),
        })
    }

    pub fn requires_token(&self) -> bool {
        self.token.is_some()
    }

    fn admits<T>(&self, request: &Request<T>) -> Result<(), Status> {
        let Some(expected) = &self.token else {
            return Ok(());
        };
        let given = request
            .metadata()
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "));
        match given {
            Some(given) if same(given.as_bytes(), expected) => Ok(()),
            _ => Err(Status::unauthenticated("a valid bearer token is required")),
        }
    }
}

/// Compares every byte whatever the first difference, so timing does not locate it.
fn same(a: &[u8], b: &[u8]) -> bool {
    let mut difference = a.len() ^ b.len();
    for index in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(index).copied(), b.get(index).copied());
        difference |= usize::from(x.unwrap_or(0) ^ y.unwrap_or(0));
    }
    difference == 0
}

type Log = Arc<dyn Fn(String) + Send + Sync>;

/// The metric service.
pub struct Service {
    releases: Arc<Releases>,
    engines: Arc<dyn Engines + Send + Sync>,
    access: Access,
    /// How many queries may be computed at once; one more is refused, not queued.
    computing: Arc<Semaphore>,
    telemetry: Arc<Telemetry>,
    log: Option<Log>,
}

impl Service {
    pub fn new(
        releases: Arc<Releases>,
        engines: Arc<dyn Engines + Send + Sync>,
        max_computing: usize,
    ) -> Self {
        let max_computing = max_computing.max(1);
        let computing = Arc::new(Semaphore::new(max_computing));
        Service {
            telemetry: Arc::new(Telemetry::new(
                Arc::clone(&releases),
                Arc::clone(&computing),
                max_computing,
            )),
            releases,
            engines,
            access: Access::default(),
            computing,
            log: None,
        }
    }

    pub fn with_access(mut self, access: Access) -> Self {
        self.access = access;
        self
    }

    /// What the service counts, for the host to expose.
    pub fn telemetry(&self) -> Arc<Telemetry> {
        Arc::clone(&self.telemetry)
    }

    /// A caller that is not admitted is counted, and nothing else is said of it.
    fn admits<T>(&self, rpc: &'static str, request: &Request<T>) -> Result<(), Status> {
        self.access.admits(request).inspect_err(|_| {
            self.telemetry.count(rpc, "unauthenticated");
        })
    }

    /// One line a request, as JSON: the call, the release, how it ended and
    /// how long it took. Never the query, a value or a credential.
    pub fn with_log(mut self, log: impl Fn(String) + Send + Sync + 'static) -> Self {
        self.log = Some(Arc::new(log));
        self
    }

    fn told(
        &self,
        rpc: &'static str,
        release: &wire::Release,
        request_id: &str,
        outcome: &'static str,
        started: Instant,
    ) {
        self.telemetry.count(rpc, outcome);
        let Some(log) = &self.log else { return };
        // What a caller wrote is logged only where it is a name.
        let name = |text: &str| {
            let plain = text.len() <= 128
                && text
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/'));
            if plain {
                text.to_owned()
            } else {
                String::new()
            }
        };
        log(json!({
            "event": "request",
            "rpc": rpc,
            "business_line": name(&release.business_line),
            "version": name(&release.version),
            "request_id": name(request_id),
            "outcome": outcome,
            "duration_ms": started.elapsed().as_millis() as u64,
        })
        .to_string());
    }

    /// Opens the release away from the request's own thread: it reads files.
    async fn snapshot(
        &self,
        release: &wire::Release,
    ) -> Result<Result<Arc<Snapshot>, ComputeError>, Status> {
        let releases = Arc::clone(&self.releases);
        let (line, version) = (release.business_line.clone(), release.version.clone());
        tokio::task::spawn_blocking(move || releases.get(&line, &version))
            .await
            .map_err(|_| Status::internal("the release could not be opened"))
    }
}

fn release_of(release: Option<wire::Release>) -> Result<wire::Release, Status> {
    release.ok_or_else(|| {
        Status::invalid_argument("`release` names the business line and the version")
    })
}

fn refusal(refusal: &pp_semantic_metric::Refusal) -> wire::Refusal {
    let code = match refusal.code {
        RefusalCode::InvalidQuery => wire::RefusalCode::InvalidQuery,
        RefusalCode::UnknownMetric => wire::RefusalCode::UnknownMetric,
        RefusalCode::UnknownDimension => wire::RefusalCode::UnknownDimension,
        RefusalCode::TimeDimension => wire::RefusalCode::TimeDimension,
        RefusalCode::UnknownImplementation => wire::RefusalCode::UnknownImplementation,
        RefusalCode::NoImplementation => wire::RefusalCode::NoImplementation,
    };
    wire::Refusal {
        code: code.into(),
        message: refusal.message.clone(),
        at: refusal.at.clone(),
        considered_json: (!refusal.considered.is_empty())
            .then(|| serde_json::to_string(&refusal.considered).unwrap_or_default()),
    }
}

/// A failure of a step, as its kind and its words. `Refused` is not one.
fn failure(error: &ComputeError) -> wire::Failure {
    let kind = match error {
        ComputeError::Release(_) | ComputeError::Refused(_) => wire::FailureKind::Release,
        ComputeError::NoConnection(_) => wire::FailureKind::NoConnection,
        ComputeError::Compile(_) => wire::FailureKind::Compile,
        ComputeError::Execute(_) => wire::FailureKind::Execute,
        ComputeError::Answer(_) => wire::FailureKind::Answer,
    };
    wire::Failure {
        kind: kind.into(),
        message: error.to_string(),
    }
}

fn outcome(error: &ComputeError) -> &'static str {
    match error {
        ComputeError::Refused(_) => "refused",
        ComputeError::Release(_) => "release",
        ComputeError::NoConnection(_) => "no-connection",
        ComputeError::Compile(_) => "compile",
        ComputeError::Execute(_) => "execute",
        ComputeError::Answer(_) => "answer",
    }
}

fn cell(value: &Value) -> wire::Cell {
    use wire::cell::Value as Sent;
    let value = match value {
        Value::Null => Sent::Null(wire::Null {}),
        Value::Bool(value) => Sent::Boolean(*value),
        Value::Number(number) => match number.as_f64() {
            Some(number) => Sent::Number(number),
            None => Sent::Text(number.to_string()),
        },
        Value::String(text) => Sent::Text(text.clone()),
        other => Sent::Text(other.to_string()),
    };
    wire::Cell { value: Some(value) }
}

fn answer(answer: &Answer) -> wire::Answer {
    wire::Answer {
        columns: answer
            .columns
            .iter()
            .map(|column| wire::Column {
                id: column.id.clone(),
                kind: match column.kind {
                    ColumnKind::Dimension => wire::ColumnKind::Dimension,
                    ColumnKind::Time => wire::ColumnKind::Time,
                    ColumnKind::Metric => wire::ColumnKind::Metric,
                }
                .into(),
            })
            .collect(),
        rows: answer
            .rows
            .iter()
            .map(|row| wire::Row {
                cells: row.iter().map(cell).collect(),
            })
            .collect(),
        basis_json: serde_json::to_string(&answer.basis).unwrap_or_default(),
    }
}

#[tonic::async_trait]
impl wire::metric_service_server::MetricService for Service {
    async fn compute(
        &self,
        request: Request<wire::QueryRequest>,
    ) -> Result<Response<wire::ComputeResponse>, Status> {
        use wire::compute_response::Result as Sent;
        self.admits("Compute", &request)?;
        let started = Instant::now();
        let request = request.into_inner();
        let release = release_of(request.release)?;
        let done = |outcome: &'static str, result: Sent| {
            self.told("Compute", &release, &request.request_id, outcome, started);
            Ok(Response::new(wire::ComputeResponse {
                result: Some(result),
            }))
        };
        let query: MetricQuery = match parse(&request.query_json) {
            Ok(query) => query,
            Err(refused) => return done("refused", Sent::Refusal(refusal(&refused))),
        };
        // No more at once than the host allows. A caller that is turned away
        // knows at once; nothing waits in a queue with an engine behind it.
        let Ok(permit) = Arc::clone(&self.computing).try_acquire_owned() else {
            self.told("Compute", &release, &request.request_id, "busy", started);
            return Err(Status::resource_exhausted(
                "the service is computing as many queries as it may",
            ));
        };
        let (releases, engines) = (Arc::clone(&self.releases), Arc::clone(&self.engines));
        let (line, version) = (release.business_line.clone(), release.version.clone());
        // Reading the release, compiling and waiting for the engine all block.
        let computed = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let snapshot = releases.get(&line, &version)?;
            compute(&snapshot, &query, engines.as_ref())
        })
        .await
        .map_err(|_| Status::internal("the computation did not finish"))?;
        match computed {
            Ok(computed) => done("ok", Sent::Answer(answer(&computed))),
            Err(ComputeError::Refused(refused)) => {
                done("refused", Sent::Refusal(refusal(&refused)))
            }
            Err(error) => done(outcome(&error), Sent::Failure(failure(&error))),
        }
    }

    async fn check(
        &self,
        request: Request<wire::QueryRequest>,
    ) -> Result<Response<wire::CheckResponse>, Status> {
        use wire::check_response::Result as Sent;
        self.admits("Check", &request)?;
        let started = Instant::now();
        let request = request.into_inner();
        let release = release_of(request.release)?;
        let done = |outcome: &'static str, result: Sent| {
            self.told("Check", &release, &request.request_id, outcome, started);
            Ok(Response::new(wire::CheckResponse {
                result: Some(result),
            }))
        };
        let query = match parse(&request.query_json) {
            Ok(query) => query,
            Err(refused) => return done("refused", Sent::Refusal(refusal(&refused))),
        };
        let snapshot = match self.snapshot(&release).await? {
            Ok(snapshot) => snapshot,
            Err(error) => return done(outcome(&error), Sent::Failure(failure(&error))),
        };
        match plan(&snapshot.bindings, &query) {
            Ok(plan) => done(
                "ok",
                Sent::PlanJson(serde_json::to_string(&plan).unwrap_or_default()),
            ),
            Err(refused) => done("refused", Sent::Refusal(refusal(&refused))),
        }
    }

    async fn list_metrics(
        &self,
        request: Request<wire::ListMetricsRequest>,
    ) -> Result<Response<wire::ListMetricsResponse>, Status> {
        use wire::list_metrics_response::Result as Sent;
        self.admits("ListMetrics", &request)?;
        let started = Instant::now();
        let release = release_of(request.into_inner().release)?;
        let (outcome, result) = match self.snapshot(&release).await? {
            Ok(snapshot) => (
                "ok",
                Sent::Metrics(wire::Metrics {
                    metrics: snapshot
                        .bindings
                        .metrics
                        .iter()
                        .map(|(id, metric)| wire::MetricSummary {
                            id: id.clone(),
                            version: metric.version,
                            name: metric.name.clone(),
                            unit: metric.unit.clone(),
                            implementations: metric
                                .implementations
                                .iter()
                                .map(|one| one.technical_metric.clone())
                                .collect(),
                        })
                        .collect(),
                }),
            ),
            Err(error) => (outcome(&error), Sent::Failure(failure(&error))),
        };
        self.told("ListMetrics", &release, "", outcome, started);
        Ok(Response::new(wire::ListMetricsResponse {
            result: Some(result),
        }))
    }

    async fn get_metric(
        &self,
        request: Request<wire::GetMetricRequest>,
    ) -> Result<Response<wire::GetMetricResponse>, Status> {
        use wire::get_metric_response::Result as Sent;
        self.admits("GetMetric", &request)?;
        let started = Instant::now();
        let request = request.into_inner();
        let release = release_of(request.release)?;
        let (outcome, result) = match self.snapshot(&release).await? {
            Ok(snapshot) => match snapshot.bindings.metrics.get(&request.metric) {
                Some(metric) => {
                    let mut document = serde_json::to_value(metric).unwrap_or_default();
                    document["id"] = request.metric.clone().into();
                    ("ok", Sent::MetricJson(document.to_string()))
                }
                None => (
                    "refused",
                    Sent::Refusal(wire::Refusal {
                        code: wire::RefusalCode::UnknownMetric.into(),
                        message: "The release has no such business metric".to_owned(),
                        at: Some("metric".to_owned()),
                        considered_json: None,
                    }),
                ),
            },
            Err(error) => (outcome(&error), Sent::Failure(failure(&error))),
        };
        self.told("GetMetric", &release, "", outcome, started);
        Ok(Response::new(wire::GetMetricResponse {
            result: Some(result),
        }))
    }
}

/// The standard health protocol. `serving` is shared with the host, which
/// clears it when it starts to drain.
pub struct HealthService {
    serving: Arc<AtomicBool>,
}

impl HealthService {
    pub fn new(serving: Arc<AtomicBool>) -> Self {
        Self { serving }
    }
}

#[tonic::async_trait]
impl health::health_server::Health for HealthService {
    async fn check(
        &self,
        request: Request<health::HealthCheckRequest>,
    ) -> Result<Response<health::HealthCheckResponse>, Status> {
        use health::health_check_response::ServingStatus;
        let service = request.into_inner().service;
        if !service.is_empty() && service != SERVICE_NAME {
            return Err(Status::not_found("unknown service"));
        }
        let status = if self.serving.load(Ordering::Relaxed) {
            ServingStatus::Serving
        } else {
            ServingStatus::NotServing
        };
        Ok(Response::new(health::HealthCheckResponse {
            status: status.into(),
        }))
    }

    type WatchStream = tokio_stream::Empty<Result<health::HealthCheckResponse, Status>>;

    /// Not offered: the protocol tells a client that receives UNIMPLEMENTED
    /// to stop watching and treat the server as healthy; probes use Check.
    async fn watch(
        &self,
        _request: Request<health::HealthCheckRequest>,
    ) -> Result<Response<Self::WatchStream>, Status> {
        Err(Status::unimplemented("health watching is not offered"))
    }
}
