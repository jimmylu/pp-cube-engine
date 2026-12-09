//! The HTTP routes: the sign-in, the session, one JSON path for each call of
//! the two services, and the pages.
//!
//! Two checks answer before any route: a request that is not a `GET`, `HEAD`
//! or `OPTIONS` carries `X-Ppcube-Request: 1` or is `403`, and a request
//! under `/api` carries a live session or is `401`. Every answer of `/api`
//! and `/auth` is `Cache-Control: no-store`, and every request is one log
//! line and one count, by the route's template and not its values.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::{to_bytes, Body};
use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{any, get, post};
use axum::Router;
use serde_json::{json, Value};

use crate::json::{self, Outcome};
use crate::oidc::Provider;
use crate::session::{self, Key, Login, Session, LOGIN_COOKIE, LOGIN_SECONDS, SESSION_COOKIE};
use crate::telemetry::Telemetry;
use crate::upstream::{catalogue, metric, within, Transport, Upstreams};
use crate::web;

/// The header a request that is not a `GET` carries, so that no form and no
/// page of another origin can send one.
pub const REQUEST_HEADER: &str = "x-ppcube-request";

/// A body of a `POST` is at most this long.
const MAX_BODY: usize = 1024 * 1024;

/// What the gateway is given at start.
pub struct Gateway {
    pub key: Key,
    pub provider: Provider,
    pub upstreams: Upstreams,
    pub session_hours: u64,
    pub web_root: Option<PathBuf>,
    pub telemetry: Arc<Telemetry>,
    pub log: Option<Box<dyn Fn(String) + Send + Sync>>,
}

type Shared = Arc<Gateway>;

/// How a request ended, for the log and the count; a handler puts it on its
/// answer, and the status says it otherwise.
#[derive(Clone, Copy)]
struct Ended(&'static str);

/// The subject a handler learnt, where the session did not say it.
#[derive(Clone)]
struct Subject(String);

fn json_answer(status: StatusCode, value: &Value, ended: &'static str) -> Response {
    let mut response = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(value.to_string()))
        .expect("an answer builds");
    response.extensions_mut().insert(Ended(ended));
    response
}

fn error(status: StatusCode, message: &str, ended: &'static str) -> Response {
    json_answer(status, &json!({ "error": message }), ended)
}

fn empty(status: StatusCode, ended: &'static str) -> Response {
    let mut response = Response::builder()
        .status(status)
        .body(Body::empty())
        .expect("an answer builds");
    response.extensions_mut().insert(Ended(ended));
    response
}

fn redirect(to: &str) -> Response {
    let mut response = Response::builder()
        .status(StatusCode::FOUND)
        .header(header::LOCATION, to)
        .body(Body::empty())
        .expect("a redirect builds");
    response.extensions_mut().insert(Ended("redirect"));
    response
}

fn with_cookie(mut response: Response, cookie: String) -> Response {
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    response
}

/// The `Cookie` headers of a request as one text.
fn cookies(request: &Request) -> String {
    request
        .headers()
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect::<Vec<_>>()
        .join("; ")
}

/// The live session a request carries, if it carries one.
fn session_of(gateway: &Gateway, request: &Request) -> Option<Session> {
    let cookies = cookies(request);
    let value = session::cookie_value(&cookies, SESSION_COOKIE)?;
    let session: Session = gateway.key.open(SESSION_COOKIE, value)?;
    session.is_live(session::now()).then_some(session)
}

/// The value of `name` in a query string.
fn query_value(uri: &Uri, name: &str) -> Option<String> {
    form_urlencoded::parse(uri.query()?.as_bytes())
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

/// A plain name: up to 128 of letters, digits, `_`, `-` and `.`, and not
/// `.` or `..`.
fn is_plain(segment: &str) -> bool {
    !segment.is_empty()
        && segment.len() <= 128
        && segment != "."
        && segment != ".."
        && segment
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

// The sign-in.

async fn login(State(gateway): State<Shared>) -> Response {
    let state = gateway.key.random();
    let nonce = gateway.key.random();
    let verifier = gateway.key.random();
    let login = Login {
        state: state.clone(),
        nonce: nonce.clone(),
        verifier: verifier.clone(),
        exp: session::now() + LOGIN_SECONDS,
    };
    let shared = Arc::clone(&gateway);
    let url = tokio::task::spawn_blocking(move || {
        shared.provider.authorization_url(&state, &nonce, &verifier)
    })
    .await;
    match url {
        Ok(Ok(url)) => with_cookie(
            redirect(&url),
            session::set_cookie(
                LOGIN_COOKIE,
                &gateway.key.seal(LOGIN_COOKIE, &login),
                LOGIN_SECONDS,
            ),
        ),
        Ok(Err(why)) => error(StatusCode::BAD_GATEWAY, &why.to_string(), "failure"),
        Err(_) => error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "the sign-in could not run",
            "error",
        ),
    }
}

async fn callback(State(gateway): State<Shared>, request: Request) -> Response {
    let cleared = session::clear_cookie(LOGIN_COOKIE);
    let refused = |message: &str| {
        with_cookie(
            error(StatusCode::BAD_REQUEST, message, "invalid"),
            cleared.clone(),
        )
    };
    let cookies = cookies(&request);
    let login: Option<Login> = session::cookie_value(&cookies, LOGIN_COOKIE)
        .and_then(|value| gateway.key.open(LOGIN_COOKIE, value));
    let Some(login) = login.filter(|login| session::now() < login.exp) else {
        return refused("no sign-in is in progress");
    };
    if query_value(request.uri(), "state").as_deref() != Some(login.state.as_str()) {
        return refused("the state is not this sign-in's");
    }
    if let Some(what) = query_value(request.uri(), "error") {
        let message = if what.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            format!("the identity provider answered {what}")
        } else {
            "the identity provider answered with an error".to_owned()
        };
        return refused(&message);
    }
    let Some(code) = query_value(request.uri(), "code").filter(|code| !code.is_empty()) else {
        return refused("the callback carries no code");
    };
    let shared = Arc::clone(&gateway);
    let nonce = login.nonce.clone();
    let identity = tokio::task::spawn_blocking(move || {
        shared.provider.exchange(&code, &login.verifier, &nonce)
    })
    .await;
    let identity = match identity {
        Ok(Ok(identity)) => identity,
        Ok(Err(why)) => return refused(&why.to_string()),
        Err(_) => {
            return with_cookie(
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the sign-in could not run",
                    "error",
                ),
                cleared,
            )
        }
    };
    let now = session::now();
    let seconds = gateway.session_hours * 3600;
    let session = Session {
        sub: identity.sub.clone(),
        name: identity.name,
        iss: gateway.provider.issuer().to_owned(),
        iat: now,
        exp: now + seconds,
    };
    gateway.telemetry.session_started();
    let mut response = with_cookie(
        with_cookie(redirect("/"), cleared),
        session::set_cookie(
            SESSION_COOKIE,
            &gateway.key.seal(SESSION_COOKIE, &session),
            seconds,
        ),
    );
    response.extensions_mut().insert(Subject(identity.sub));
    response
}

async fn logout() -> Response {
    with_cookie(
        empty(StatusCode::NO_CONTENT, "answer"),
        session::clear_cookie(SESSION_COOKIE),
    )
}

async fn current_session(State(gateway): State<Shared>, request: Request) -> Response {
    match session_of(&gateway, &request) {
        Some(session) => json_answer(StatusCode::OK, &session.as_json(), "answer"),
        None => empty(StatusCode::UNAUTHORIZED, "unauthenticated"),
    }
}

// The calls.

/// One call on a service, as a path names it.
#[derive(Debug, PartialEq, Eq)]
enum Call {
    ListReleases {
        line: String,
    },
    ListObjects {
        release: Release,
        kind: Option<catalogue::AssetKind>,
    },
    GetObject {
        release: Release,
        kind: catalogue::AssetKind,
        id: String,
    },
    GetModel {
        release: Release,
        name: Option<String>,
    },
    GetLineage {
        release: Release,
        kind: Option<catalogue::AssetKind>,
        id: Option<String>,
    },
    ListMetrics {
        release: Release,
    },
    GetMetric {
        release: Release,
        id: String,
    },
    Check {
        release: Release,
    },
    Compute {
        release: Release,
    },
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Release {
    line: String,
    version: String,
}

/// Why a path is not a call.
#[derive(Debug, PartialEq, Eq)]
enum Reject {
    NotFound,
    MethodNotAllowed,
    Invalid(&'static str),
}

impl Call {
    /// The route's template: the path with its values replaced by their names.
    fn template(&self) -> &'static str {
        match self {
            Call::ListReleases { .. } => "/api/v1/lines/{line}/releases",
            Call::ListObjects { .. } => "/api/v1/lines/{line}/releases/{version}/objects",
            Call::GetObject { .. } => "/api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}",
            Call::GetModel { .. } => "/api/v1/lines/{line}/releases/{version}/model",
            Call::GetLineage { .. } => "/api/v1/lines/{line}/releases/{version}/lineage",
            Call::ListMetrics { .. } => "/api/v1/lines/{line}/releases/{version}/metrics",
            Call::GetMetric { .. } => "/api/v1/lines/{line}/releases/{version}/metrics/{id}",
            Call::Check { .. } => "/api/v1/lines/{line}/releases/{version}/query/check",
            Call::Compute { .. } => "/api/v1/lines/{line}/releases/{version}/query/compute",
        }
    }

    /// The call a path and a method name. `method` is `None` to name the
    /// route alone, whatever the method.
    fn parse(method: Option<&Method>, uri: &Uri) -> Result<Call, Reject> {
        let path = uri.path();
        let rest = path
            .strip_prefix("/api/v1/lines/")
            .ok_or(Reject::NotFound)?;
        let segments: Vec<&str> = rest.split('/').collect();
        // The line is one to three segments; what follows `releases` is none,
        // or two to four more.
        let at = (1..=3usize)
            .find(|&i| {
                segments.get(i) == Some(&"releases") && matches!(segments.len() - i - 1, 0 | 2..=4)
            })
            .ok_or(Reject::NotFound)?;
        let (line, tail) = (&segments[..at], &segments[at + 1..]);
        if !line.iter().all(|segment| is_plain(segment)) {
            return Err(Reject::Invalid("a segment of the line is not a plain name"));
        }
        let line = line.join("/");
        let is_get = |call: Call| match method {
            Some(m) if m != Method::GET && m != Method::HEAD => Err(Reject::MethodNotAllowed),
            _ => Ok(call),
        };
        let is_post = |call: Call| match method {
            Some(m) if m != Method::POST => Err(Reject::MethodNotAllowed),
            _ => Ok(call),
        };
        let kind_of = |name: &str| {
            json::asset_kind_of(name).ok_or(Reject::Invalid("the kind is not one of the six"))
        };
        let query_kind = || -> Result<Option<catalogue::AssetKind>, Reject> {
            query_value(uri, "kind")
                .map(|name| kind_of(&name))
                .transpose()
        };
        let plain = |value: String, what: &'static str| {
            if is_plain(&value) {
                Ok(value)
            } else {
                Err(Reject::Invalid(what))
            }
        };
        if tail.is_empty() {
            return is_get(Call::ListReleases { line });
        }
        let version = plain(tail[0].to_owned(), "the version is not a plain name")?;
        let release = Release { line, version };
        match &tail[1..] {
            ["objects"] => is_get(Call::ListObjects {
                release,
                kind: query_kind()?,
            }),
            ["objects", kind, id] => is_get(Call::GetObject {
                release,
                kind: kind_of(kind)?,
                id: plain((*id).to_owned(), "the id is not a plain name")?,
            }),
            ["model"] => is_get(Call::GetModel {
                release,
                name: query_value(uri, "name")
                    .map(|name| plain(name, "the name is not a plain name"))
                    .transpose()?,
            }),
            ["lineage"] => {
                let kind = query_kind()?;
                let id = query_value(uri, "id")
                    .map(|id| plain(id, "the id is not a plain name"))
                    .transpose()?;
                if kind.is_some() != id.is_some() {
                    return Err(Reject::Invalid(
                        "the lineage of an object needs kind and id",
                    ));
                }
                is_get(Call::GetLineage { release, kind, id })
            }
            ["metrics"] => is_get(Call::ListMetrics { release }),
            ["metrics", id] => is_get(Call::GetMetric {
                release,
                id: plain((*id).to_owned(), "the id is not a plain name")?,
            }),
            ["query", "check"] => is_post(Call::Check { release }),
            ["query", "compute"] => is_post(Call::Compute { release }),
            _ => Err(Reject::NotFound),
        }
    }
}

/// The template of the route `uri` names, for the log and the count.
fn template_of(uri: &Uri) -> &'static str {
    match uri.path() {
        "/auth/login" => "/auth/login",
        "/auth/callback" => "/auth/callback",
        "/auth/logout" => "/auth/logout",
        "/api/v1/session" => "/api/v1/session",
        _ => Call::parse(None, uri).map_or("other", |call| call.template()),
    }
}

fn catalogue_release(release: &Release) -> Option<catalogue::Release> {
    Some(catalogue::Release {
        business_line: release.line.clone(),
        version: release.version.clone(),
    })
}

fn metric_release(release: &Release) -> Option<metric::Release> {
    Some(metric::Release {
        business_line: release.line.clone(),
        version: release.version.clone(),
    })
}

/// An outcome of a service as an answer.
fn answer(outcome: Option<Outcome>) -> Response {
    match outcome {
        Some(Outcome::Answer(value)) => json_answer(StatusCode::OK, &value, "answer"),
        Some(Outcome::Refusal(refusal)) => json_answer(
            StatusCode::UNPROCESSABLE_ENTITY,
            &json!({ "refusal": refusal }),
            "refusal",
        ),
        Some(Outcome::Failure(failure)) => json_answer(
            StatusCode::BAD_GATEWAY,
            &json!({ "failure": failure }),
            "failure",
        ),
        None => error(
            StatusCode::BAD_GATEWAY,
            "the service answered with no result",
            "error",
        ),
    }
}

/// Why a service gave no result, as an answer.
fn transport(why: Transport) -> Response {
    match why {
        Transport::Unreachable => error(
            StatusCode::SERVICE_UNAVAILABLE,
            "the service cannot be reached",
            "unreachable",
        ),
        Transport::Late => error(
            StatusCode::GATEWAY_TIMEOUT,
            "the service did not answer in time",
            "late",
        ),
        Transport::Invalid(message) => error(StatusCode::BAD_REQUEST, &message, "invalid"),
        Transport::Status(code) => error(
            StatusCode::BAD_GATEWAY,
            &format!("the service answered {code:?}"),
            "error",
        ),
    }
}

/// The body of a query, as text; otherwise the status and the reason it is
/// not one.
async fn query_body(request: Request) -> Result<String, (StatusCode, &'static str)> {
    let bytes = to_bytes(request.into_body(), MAX_BODY).await.map_err(|_| {
        (
            StatusCode::PAYLOAD_TOO_LARGE,
            "the body is too long or was cut",
        )
    })?;
    String::from_utf8(bytes.to_vec())
        .map_err(|_| (StatusCode::BAD_REQUEST, "the body is not UTF-8"))
}

async fn lines(State(gateway): State<Shared>, request: Request) -> Response {
    let call = match Call::parse(Some(request.method()), request.uri()) {
        Ok(call) => call,
        Err(Reject::NotFound) => return empty(StatusCode::NOT_FOUND, "not-found"),
        Err(Reject::MethodNotAllowed) => return empty(StatusCode::METHOD_NOT_ALLOWED, "invalid"),
        Err(Reject::Invalid(why)) => return error(StatusCode::BAD_REQUEST, why, "invalid"),
    };
    let up = &gateway.upstreams;
    let deadline = up.call;
    let cat = &up.catalogue;
    let met = &up.metric;
    let result: Result<Option<Outcome>, Transport> = match call {
        Call::ListReleases { line } => within(
            deadline,
            cat.catalogue().list_releases(cat.request(
                catalogue::ListReleasesRequest {
                    business_line: line,
                },
                deadline,
            )),
        )
        .await
        .map(json::list_releases),
        Call::ListObjects { release, kind } => within(
            deadline,
            cat.catalogue().list_objects(cat.request(
                catalogue::ListObjectsRequest {
                    release: catalogue_release(&release),
                    kind: kind.map(|k| k as i32),
                },
                deadline,
            )),
        )
        .await
        .map(json::list_objects),
        Call::GetObject { release, kind, id } => within(
            deadline,
            cat.catalogue().get_object(cat.request(
                catalogue::GetObjectRequest {
                    release: catalogue_release(&release),
                    kind: kind as i32,
                    id,
                },
                deadline,
            )),
        )
        .await
        .map(json::get_object),
        Call::GetModel { release, name } => within(
            deadline,
            cat.catalogue().get_generated_model(cat.request(
                catalogue::GetGeneratedModelRequest {
                    release: catalogue_release(&release),
                    name,
                },
                deadline,
            )),
        )
        .await
        .map(json::get_generated_model),
        Call::GetLineage { release, kind, id } => within(
            deadline,
            cat.catalogue().get_lineage(cat.request(
                catalogue::GetLineageRequest {
                    release: catalogue_release(&release),
                    kind: kind.map(|k| k as i32),
                    id,
                },
                deadline,
            )),
        )
        .await
        .map(json::get_lineage),
        Call::ListMetrics { release } => within(
            deadline,
            met.metric().list_metrics(met.request(
                metric::ListMetricsRequest {
                    release: metric_release(&release),
                },
                deadline,
            )),
        )
        .await
        .map(json::list_metrics),
        Call::GetMetric { release, id } => within(
            deadline,
            met.metric().get_metric(met.request(
                metric::GetMetricRequest {
                    release: metric_release(&release),
                    metric: id,
                },
                deadline,
            )),
        )
        .await
        .map(json::get_metric),
        Call::Check { release } => {
            let query_json = match query_body(request).await {
                Ok(body) => body,
                Err((status, why)) => return error(status, why, "invalid"),
            };
            within(
                deadline,
                met.metric().check(met.request(
                    metric::QueryRequest {
                        release: metric_release(&release),
                        query_json,
                        request_id: gateway.key.random(),
                    },
                    deadline,
                )),
            )
            .await
            .map(json::check)
        }
        Call::Compute { release } => {
            let query_json = match query_body(request).await {
                Ok(body) => body,
                Err((status, why)) => return error(status, why, "invalid"),
            };
            let deadline = up.compute;
            within(
                deadline,
                met.metric().compute(met.request(
                    metric::QueryRequest {
                        release: metric_release(&release),
                        query_json,
                        request_id: gateway.key.random(),
                    },
                    deadline,
                )),
            )
            .await
            .map(json::compute)
        }
    };
    match result {
        Ok(outcome) => answer(outcome),
        Err(why) => transport(why),
    }
}

// The pages.

async fn pages(State(gateway): State<Shared>, request: Request) -> Response {
    if request.method() != Method::GET && request.method() != Method::HEAD {
        return empty(StatusCode::METHOD_NOT_ALLOWED, "invalid");
    }
    let path = request.uri().path();
    if path.starts_with("/api/") || path.starts_with("/auth/") || path == "/api" || path == "/auth"
    {
        return empty(StatusCode::NOT_FOUND, "not-found");
    }
    match &gateway.web_root {
        Some(root) => {
            let mut response = web::serve(root, path).await;
            let ended = if response.status() == StatusCode::OK {
                "answer"
            } else {
                "not-found"
            };
            response.extensions_mut().insert(Ended(ended));
            response
        }
        None => empty(StatusCode::NOT_FOUND, "not-found"),
    }
}

// The checks around every route.

fn ended_of(response: &Response) -> &'static str {
    if let Some(Ended(ended)) = response.extensions().get::<Ended>() {
        return ended;
    }
    match response.status().as_u16() {
        200..=299 => "answer",
        300..=399 => "redirect",
        401 => "unauthenticated",
        403 => "forbidden",
        404 => "not-found",
        422 => "refusal",
        503 => "unreachable",
        504 => "late",
        400..=499 => "invalid",
        502 => "failure",
        _ => "error",
    }
}

async fn around(State(gateway): State<Shared>, request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let route = template_of(request.uri());
    let protected = path == "/api" || path.starts_with("/api/");
    let guarded = path == "/auth" || path.starts_with("/auth/");
    let session = session_of(&gateway, &request);
    let mut subject = session.as_ref().map(|s| s.sub.clone());

    let needs_header = !matches!(method, Method::GET | Method::HEAD | Method::OPTIONS);
    let has_header = request
        .headers()
        .get(REQUEST_HEADER)
        .is_some_and(|value| value.as_bytes() == b"1");
    let mut response = if needs_header && !has_header {
        error(
            StatusCode::FORBIDDEN,
            "a request that is not a GET carries X-Ppcube-Request: 1",
            "forbidden",
        )
    } else if protected && session.is_none() {
        empty(StatusCode::UNAUTHORIZED, "unauthenticated")
    } else {
        next.run(request).await
    };

    if protected || guarded {
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    if let Some(Subject(sub)) = response.extensions().get::<Subject>() {
        subject = Some(sub.clone());
    }
    let ended = ended_of(&response);
    gateway.telemetry.count(route, ended);
    if let Some(log) = &gateway.log {
        let line = json!({
            "event": "request",
            "method": method.as_str(),
            "route": route,
            "status": response.status().as_u16(),
            "outcome": ended,
            "duration_ms": elapsed_ms(started.elapsed()),
            "subject": subject,
        });
        log(line.to_string());
    }
    response
}

fn elapsed_ms(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// The gateway's router.
pub fn router(gateway: Gateway) -> Router {
    let shared = Arc::new(gateway);
    Router::new()
        .route("/auth/login", get(login))
        .route("/auth/callback", get(callback))
        .route("/auth/logout", post(logout))
        .route("/api/v1/session", get(current_session))
        .route("/api/v1/lines/{*rest}", any(lines))
        .fallback(pages)
        .layer(middleware::from_fn_with_state(Arc::clone(&shared), around))
        .with_state(shared)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uri(text: &str) -> Uri {
        text.parse().unwrap()
    }

    // scenario: P2-GW-005
    #[test]
    fn paths_name_calls_or_are_rejected() {
        let release = Release {
            line: "property/claims".to_owned(),
            version: "v1".to_owned(),
        };
        assert_eq!(
            Call::parse(
                Some(&Method::GET),
                &uri("/api/v1/lines/property/claims/releases")
            ),
            Ok(Call::ListReleases {
                line: "property/claims".to_owned()
            })
        );
        assert_eq!(
            Call::parse(
                Some(&Method::GET),
                &uri("/api/v1/lines/property/claims/releases/v1/objects/dataset/claims_paid")
            ),
            Ok(Call::GetObject {
                release: release.clone(),
                kind: catalogue::AssetKind::Dataset,
                id: "claims_paid".to_owned()
            })
        );
        assert_eq!(
            Call::parse(
                Some(&Method::GET),
                &uri("/api/v1/lines/claims/releases/v1/lineage?kind=view&id=by_line")
            ),
            Ok(Call::GetLineage {
                release: Release {
                    line: "claims".to_owned(),
                    version: "v1".to_owned()
                },
                kind: Some(catalogue::AssetKind::AnalysisView),
                id: Some("by_line".to_owned())
            })
        );
        assert_eq!(
            Call::parse(
                Some(&Method::POST),
                &uri("/api/v1/lines/property/claims/releases/v1/query/compute")
            ),
            Ok(Call::Compute { release })
        );
        assert_eq!(
            Call::parse(
                Some(&Method::GET),
                &uri("/api/v1/lines/claims/releases/v1/query/compute")
            ),
            Err(Reject::MethodNotAllowed)
        );
        assert_eq!(
            Call::parse(
                Some(&Method::GET),
                &uri("/api/v1/lines/claims/releases/v%201/metrics")
            ),
            Err(Reject::Invalid("the version is not a plain name"))
        );
        assert_eq!(
            Call::parse(
                Some(&Method::GET),
                &uri("/api/v1/lines/claims/releases/v1/objects/views/x")
            ),
            Err(Reject::Invalid("the kind is not one of the six"))
        );
        assert_eq!(
            Call::parse(
                Some(&Method::GET),
                &uri("/api/v1/lines/claims/releases/v1/nothing")
            ),
            Err(Reject::NotFound)
        );
        assert_eq!(
            Call::parse(Some(&Method::GET), &uri("/api/v1/lines/a/b/c/d/releases")),
            Err(Reject::NotFound)
        );
        assert_eq!(
            template_of(&uri("/api/v1/lines/claims/releases/v1/objects/dataset/x")),
            "/api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}"
        );
        assert_eq!(template_of(&uri("/somewhere")), "other");
        assert!(!is_plain("..") && !is_plain("") && is_plain("v1.2-a_b"));
    }
}
