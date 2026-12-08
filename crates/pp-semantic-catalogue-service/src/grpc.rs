//! The service over gRPC: requests to `pp-semantic-catalogue`, its results as messages.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use pp_semantic_catalogue::{
    releases as records_of, AssetKind, Error, Focus, Generated, Lineage, ModelFile, Node, Object,
    ObjectSummary, Reference, ReferenceKind, Release, ReleaseRecord,
};
use pp_semantic_release::line_name;
use serde_json::json;
use tonic::{Request, Response, Status};

use crate::releases::Releases;
use crate::telemetry::Telemetry;

pub mod wire {
    tonic::include_proto!("ppcube.catalogue.v1");
}
pub mod health {
    tonic::include_proto!("grpc.health.v1");
}

/// The name health probes may ask about, besides the empty name for the whole server.
pub const SERVICE_NAME: &str = "ppcube.catalogue.v1.CatalogueService";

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

/// The catalogue service.
pub struct Service {
    releases: Arc<Releases>,
    access: Access,
    telemetry: Arc<Telemetry>,
    log: Option<Log>,
}

impl Service {
    pub fn new(releases: Arc<Releases>) -> Self {
        Service {
            telemetry: Arc::new(Telemetry::new(Arc::clone(&releases))),
            releases,
            access: Access::default(),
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

    /// One line a request, as JSON: the call, the release, how it ended and
    /// how long it took. Never a definition, an object or a credential.
    pub fn with_log(mut self, log: impl Fn(String) + Send + Sync + 'static) -> Self {
        self.log = Some(Arc::new(log));
        self
    }

    /// A caller that is not admitted is counted, and nothing else is said of it.
    fn admits<T>(&self, rpc: &'static str, request: &Request<T>) -> Result<(), Status> {
        self.access.admits(request).inspect_err(|_| {
            self.telemetry.count(rpc, "unauthenticated");
        })
    }

    fn told(
        &self,
        rpc: &'static str,
        line: &str,
        version: &str,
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
            "business_line": name(line),
            "version": name(version),
            "outcome": outcome,
            "duration_ms": started.elapsed().as_millis() as u64,
        })
        .to_string());
    }

    /// A request that is not one is told so; it is counted and logged as it ended.
    fn not_a_request(
        &self,
        rpc: &'static str,
        line: &str,
        version: &str,
        what: &'static str,
        started: Instant,
    ) -> Status {
        self.told(rpc, line, version, "invalid-argument", started);
        Status::invalid_argument(what)
    }

    /// Opens the release away from the request's own thread: it reads files.
    async fn open(&self, release: &wire::Release) -> Result<Result<Arc<Release>, Error>, Status> {
        let releases = Arc::clone(&self.releases);
        let (line, version) = (release.business_line.clone(), release.version.clone());
        tokio::task::spawn_blocking(move || releases.get(&line, &version))
            .await
            .map_err(|_| Status::internal("the release could not be opened"))
    }
}

const NO_RELEASE: &str = "`release` names the business line and the version";
const NO_KIND: &str = "`kind` is one of the six kinds of asset";
const NO_ID: &str = "`id` names the object";
const NO_LINE: &str =
    "`business_line` is one to three levels of lower-case letters, digits, `_` and `-`";

/// The kind a request names, or the invalid argument it is not one of the six.
fn kind_of(kind: i32) -> Result<AssetKind, Status> {
    match wire::AssetKind::try_from(kind) {
        Ok(wire::AssetKind::Dimension) => Ok(AssetKind::Dimension),
        Ok(wire::AssetKind::Dataset) => Ok(AssetKind::Dataset),
        Ok(wire::AssetKind::AnalysisView) => Ok(AssetKind::View),
        Ok(wire::AssetKind::BusinessMetric) => Ok(AssetKind::BusinessMetric),
        Ok(wire::AssetKind::TechnicalMetric) => Ok(AssetKind::TechnicalMetric),
        Ok(wire::AssetKind::Baseline) => Ok(AssetKind::Baseline),
        _ => Err(Status::invalid_argument(NO_KIND)),
    }
}

fn asset_kind(kind: AssetKind) -> wire::AssetKind {
    match kind {
        AssetKind::Dimension => wire::AssetKind::Dimension,
        AssetKind::Dataset => wire::AssetKind::Dataset,
        AssetKind::View => wire::AssetKind::AnalysisView,
        AssetKind::BusinessMetric => wire::AssetKind::BusinessMetric,
        AssetKind::TechnicalMetric => wire::AssetKind::TechnicalMetric,
        AssetKind::Baseline => wire::AssetKind::Baseline,
    }
}

fn refusal(code: wire::RefusalCode, message: &str, at: &str) -> wire::Refusal {
    wire::Refusal {
        code: code.into(),
        message: message.to_owned(),
        at: Some(at.to_owned()),
    }
}

/// A failure of a step, as its kind and its words.
fn failure(error: &Error) -> wire::Failure {
    wire::Failure {
        kind: wire::FailureKind::Release.into(),
        message: error.to_string(),
    }
}

fn record(record: &ReleaseRecord) -> wire::ReleaseRecord {
    wire::ReleaseRecord {
        version: record.version.clone(),
        model_digest: record.model_digest.clone(),
        assets: record
            .assets
            .iter()
            .map(|(kind, count)| wire::KindCount {
                kind: asset_kind(*kind).into(),
                count: *count as u32,
            })
            .collect(),
        checks: record.checks.as_ref().map(|checks| wire::Checks {
            passed: checks.passed as u32,
            failed: checks.failed as u32,
            not_run: checks.not_run as u32,
            required: checks.required,
            period_json: checks.period.to_string(),
        }),
    }
}

fn summary(summary: &ObjectSummary) -> wire::ObjectSummary {
    let (kind, name, file) = match &summary.generates {
        Generated::None => (wire::GeneratedKind::None, None, None),
        Generated::Cube { name, file } => (wire::GeneratedKind::Cube, Some(name), Some(file)),
        Generated::View { name, file } => (wire::GeneratedKind::View, Some(name), Some(file)),
        Generated::Measure { name, file } => (wire::GeneratedKind::Measure, Some(name), Some(file)),
    };
    wire::ObjectSummary {
        kind: asset_kind(summary.kind).into(),
        id: summary.id.clone(),
        version: summary.version,
        name: summary.name.clone(),
        owner: summary.owner.clone(),
        generated: Some(wire::Generated {
            kind: kind.into(),
            name: name.cloned(),
            file: file.cloned(),
        }),
    }
}

fn page(object: &Object) -> wire::Object {
    wire::Object {
        summary: Some(summary(&object.summary)),
        file: object.file.clone(),
        digest: object.digest.clone(),
        definition_text: object.definition_text.clone(),
        definition_json: object.definition_json.to_string(),
        facts_json: object.facts.to_string(),
        checks_json: object.checks.as_ref().map(|checks| checks.to_string()),
    }
}

fn model_file(file: &ModelFile) -> wire::ModelFile {
    wire::ModelFile {
        path: file.path.clone(),
        kind: match file.kind.as_str() {
            "cube" => wire::ModelFileKind::Cube,
            "view" => wire::ModelFileKind::View,
            _ => wire::ModelFileKind::Bindings,
        }
        .into(),
        name: file.name.clone(),
        text: file.text.clone(),
    }
}

fn node(node: &Node) -> wire::Node {
    match node {
        Node::Asset { kind, id } => wire::Node {
            kind: wire::NodeKind::Asset.into(),
            asset_kind: asset_kind(*kind).into(),
            id: id.clone(),
            data_source: None,
        },
        Node::Table { data_source, table } => wire::Node {
            kind: wire::NodeKind::Table.into(),
            asset_kind: wire::AssetKind::Unspecified.into(),
            id: table.clone(),
            data_source: Some(data_source.clone()),
        },
    }
}

fn how(how: ReferenceKind) -> wire::ReferenceKind {
    match how {
        ReferenceKind::ReadsTable => wire::ReferenceKind::ReadsTable,
        ReferenceKind::FieldStandsFor => wire::ReferenceKind::FieldStandsFor,
        ReferenceKind::Join => wire::ReferenceKind::Join,
        ReferenceKind::ViewPath => wire::ReferenceKind::ViewPath,
        ReferenceKind::ViewFieldStandsFor => wire::ReferenceKind::ViewFieldStandsFor,
        ReferenceKind::Implements => wire::ReferenceKind::Implements,
        ReferenceKind::DefinedOn => wire::ReferenceKind::DefinedOn,
        ReferenceKind::Input => wire::ReferenceKind::Input,
        ReferenceKind::ReconciledWith => wire::ReferenceKind::ReconciledWith,
        ReferenceKind::ValuesOf => wire::ReferenceKind::ValuesOf,
        ReferenceKind::SlicedBy => wire::ReferenceKind::SlicedBy,
        ReferenceKind::Parent => wire::ReferenceKind::Parent,
    }
}

fn reference(reference: &Reference) -> wire::Reference {
    wire::Reference {
        from: Some(node(&reference.from)),
        to: Some(node(&reference.to)),
        how: how(reference.how).into(),
    }
}

fn focus(focus: &Focus) -> wire::Focus {
    wire::Focus {
        references: focus.references.iter().map(reference).collect(),
        referenced_by: focus.referenced_by.iter().map(reference).collect(),
        depends_on: focus.depends_on.iter().map(node).collect(),
        dependents: focus.dependents.iter().map(node).collect(),
    }
}

fn lineage(lineage: &Lineage) -> wire::Lineage {
    wire::Lineage {
        nodes: lineage.nodes.iter().map(node).collect(),
        references: lineage.references.iter().map(reference).collect(),
        focus: lineage.focus.as_ref().map(focus),
    }
}

#[tonic::async_trait]
impl wire::catalogue_service_server::CatalogueService for Service {
    async fn list_releases(
        &self,
        request: Request<wire::ListReleasesRequest>,
    ) -> Result<Response<wire::ListReleasesResponse>, Status> {
        use wire::list_releases_response::Result as Sent;
        self.admits("ListReleases", &request)?;
        let started = Instant::now();
        let line = request.into_inner().business_line;
        // A name that is not a business line is not a request.
        if !line_name(&line) {
            return Err(self.not_a_request("ListReleases", &line, "", NO_LINE, started));
        }
        let releases = Arc::clone(&self.releases);
        let listed = tokio::task::spawn_blocking({
            let line = line.clone();
            move || records_of(releases.repository(), &line)
        })
        .await
        .map_err(|_| Status::internal("the releases could not be listed"))?;
        let (outcome, result) = match listed {
            Ok(records) => (
                "ok",
                Sent::Releases(wire::Releases {
                    releases: records.iter().map(record).collect(),
                }),
            ),
            Err(error) => ("release", Sent::Failure(failure(&error))),
        };
        self.told("ListReleases", &line, "", outcome, started);
        Ok(Response::new(wire::ListReleasesResponse {
            result: Some(result),
        }))
    }

    async fn list_objects(
        &self,
        request: Request<wire::ListObjectsRequest>,
    ) -> Result<Response<wire::ListObjectsResponse>, Status> {
        use wire::list_objects_response::Result as Sent;
        self.admits("ListObjects", &request)?;
        let started = Instant::now();
        let request = request.into_inner();
        let Some(release) = request.release.clone() else {
            return Err(self.not_a_request("ListObjects", "", "", NO_RELEASE, started));
        };
        let kind = match request.kind.map(kind_of).transpose() {
            Ok(kind) => kind,
            Err(status) => {
                self.told(
                    "ListObjects",
                    &release.business_line,
                    &release.version,
                    "invalid-argument",
                    started,
                );
                return Err(status);
            }
        };
        let (outcome, result) = match self.open(&release).await? {
            Ok(opened) => (
                "ok",
                Sent::Objects(wire::Objects {
                    objects: opened.objects(kind).iter().map(summary).collect(),
                }),
            ),
            Err(error) => ("release", Sent::Failure(failure(&error))),
        };
        self.told(
            "ListObjects",
            &release.business_line,
            &release.version,
            outcome,
            started,
        );
        Ok(Response::new(wire::ListObjectsResponse {
            result: Some(result),
        }))
    }

    async fn get_object(
        &self,
        request: Request<wire::GetObjectRequest>,
    ) -> Result<Response<wire::GetObjectResponse>, Status> {
        use wire::get_object_response::Result as Sent;
        self.admits("GetObject", &request)?;
        let started = Instant::now();
        let request = request.into_inner();
        let named = request.release.clone().unwrap_or_default();
        let (line, version) = (&named.business_line, &named.version);
        // A request that names no release, no kind of the six or no id is
        // not a request.
        if request.release.is_none() {
            return Err(self.not_a_request("GetObject", line, version, NO_RELEASE, started));
        }
        if request.id.is_empty() {
            return Err(self.not_a_request("GetObject", line, version, NO_ID, started));
        }
        let kind = match kind_of(request.kind) {
            Ok(kind) => kind,
            Err(status) => {
                self.told("GetObject", line, version, "invalid-argument", started);
                return Err(status);
            }
        };
        let (outcome, result) = match self.open(&named).await? {
            Ok(opened) => match opened.object(kind, &request.id) {
                Some(object) => ("ok", Sent::Object(page(&object))),
                None => (
                    "refused",
                    Sent::Refusal(refusal(
                        wire::RefusalCode::UnknownObject,
                        "The release has no such object",
                        "id",
                    )),
                ),
            },
            Err(error) => ("release", Sent::Failure(failure(&error))),
        };
        self.told("GetObject", line, version, outcome, started);
        Ok(Response::new(wire::GetObjectResponse {
            result: Some(result),
        }))
    }

    async fn get_generated_model(
        &self,
        request: Request<wire::GetGeneratedModelRequest>,
    ) -> Result<Response<wire::GetGeneratedModelResponse>, Status> {
        use wire::get_generated_model_response::Result as Sent;
        self.admits("GetGeneratedModel", &request)?;
        let started = Instant::now();
        let request = request.into_inner();
        let Some(release) = request.release.clone() else {
            return Err(self.not_a_request("GetGeneratedModel", "", "", NO_RELEASE, started));
        };
        let (outcome, result) = match self.open(&release).await? {
            Ok(opened) => match &request.name {
                None => {
                    let generated = opened.generated();
                    (
                        "ok",
                        Sent::Model(wire::GeneratedModel {
                            model_digest: generated.digest,
                            files: generated.files.iter().map(model_file).collect(),
                        }),
                    )
                }
                Some(name) => match opened.generated_file(name) {
                    Some(file) => (
                        "ok",
                        Sent::Model(wire::GeneratedModel {
                            model_digest: opened.model_digest().to_owned(),
                            files: vec![model_file(&file)],
                        }),
                    ),
                    None => (
                        "refused",
                        Sent::Refusal(refusal(
                            wire::RefusalCode::UnknownFile,
                            "The release has no such file",
                            "name",
                        )),
                    ),
                },
            },
            Err(error) => ("release", Sent::Failure(failure(&error))),
        };
        self.told(
            "GetGeneratedModel",
            &release.business_line,
            &release.version,
            outcome,
            started,
        );
        Ok(Response::new(wire::GetGeneratedModelResponse {
            result: Some(result),
        }))
    }

    async fn get_lineage(
        &self,
        request: Request<wire::GetLineageRequest>,
    ) -> Result<Response<wire::GetLineageResponse>, Status> {
        use wire::get_lineage_response::Result as Sent;
        self.admits("GetLineage", &request)?;
        let started = Instant::now();
        let request = request.into_inner();
        let named = request.release.clone().unwrap_or_default();
        let (line, version) = (&named.business_line, &named.version);
        if request.release.is_none() {
            return Err(self.not_a_request("GetLineage", line, version, NO_RELEASE, started));
        }
        // A kind and an id name the object together, or neither is given.
        let object = match (request.kind, &request.id) {
            (None, None) => None,
            (Some(kind), Some(id)) if !id.is_empty() => match kind_of(kind) {
                Ok(kind) => Some((kind, id.clone())),
                Err(status) => {
                    self.told("GetLineage", line, version, "invalid-argument", started);
                    return Err(status);
                }
            },
            _ => {
                return Err(self.not_a_request(
                    "GetLineage",
                    line,
                    version,
                    "`kind` and `id` name the object together",
                    started,
                ));
            }
        };
        let (outcome, result) = match self.open(&named).await? {
            Ok(opened) => {
                match opened.lineage(object.as_ref().map(|(kind, id)| (*kind, id.as_str()))) {
                    Some(found) => ("ok", Sent::Lineage(lineage(&found))),
                    None => (
                        "refused",
                        Sent::Refusal(refusal(
                            wire::RefusalCode::UnknownObject,
                            "The release has no such object",
                            "id",
                        )),
                    ),
                }
            }
            Err(error) => ("release", Sent::Failure(failure(&error))),
        };
        self.told("GetLineage", line, version, outcome, started);
        Ok(Response::new(wire::GetLineageResponse {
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
