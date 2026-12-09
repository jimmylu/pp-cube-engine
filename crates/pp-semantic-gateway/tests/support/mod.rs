//! What a gateway needs around it, in one test process: a release, the two
//! services, a stand-in engine, a stand-in identity provider, and a browser
//! that keeps cookies and follows no redirect.

#![allow(dead_code)]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use pp_cube_compile::{Compiled, DialectId};
use pp_semantic_catalogue_service::grpc::wire::catalogue_service_server::CatalogueServiceServer;
use pp_semantic_compute::Engines;
use pp_semantic_execute::{ExecuteError, Rows};
use pp_semantic_release::{build, publish, AssetFile, Directory};
use pp_semantic_service::grpc::wire::metric_service_server::MetricServiceServer;
use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
use serde_json::{json, Value};
use tonic::transport::{Identity, Server, ServerTlsConfig};

pub const LINE: &str = "claims";
pub const VERSION: &str = "v1";
pub const TOKEN: &str = "a-read-token-of-sixteen-or-more";
pub const SESSION_KEY: &str = "a-session-key-of-thirty-two-characters-or-more";
pub const CLIENT_ID: &str = "ppcube-web";
pub const CLIENT_SECRET: &str = "a-client-secret-of-sixteen-or-more";

/// A directory for one test, removed when the test ends.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "ppcube-gateway-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }

    /// With the conformance assets released as `LINE/VERSION`, and the files
    /// a gateway reads at start.
    pub fn released() -> Self {
        let scratch = Self::new();
        let release = build(VERSION, &assets()).unwrap_or_else(|error| panic!("{error}"));
        publish(&Directory::new(&scratch.0), LINE, &release).unwrap();
        scratch.write("session.key", &format!("{SESSION_KEY}\n"));
        scratch.write("oidc.client_secret", &format!("{CLIENT_SECRET}\n"));
        scratch.write("metric.token", &format!("{TOKEN}\n"));
        scratch.write("catalogue.token", &format!("{TOKEN}\n"));
        scratch
    }

    pub fn repository(&self) -> Directory {
        Directory::new(&self.0)
    }

    pub fn path(&self, key: &str) -> PathBuf {
        self.0.join(key)
    }

    pub fn text(&self, key: &str) -> String {
        self.path(key).display().to_string()
    }

    pub fn write(&self, key: &str, text: &str) {
        let path = self.path(key);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn assets() -> Vec<AssetFile> {
    pp_cube_conformance::semantic::ASSETS
        .iter()
        .map(|(_, place, text)| AssetFile {
            path: format!("{place}.yaml"),
            text: (*text).to_owned(),
        })
        .collect()
}

/// A self-signed certificate for `localhost`, made by the system's openssl.
pub fn certificate(scratch: &Scratch) -> (PathBuf, PathBuf) {
    let (cert, key, config) = (
        scratch.path("cert.pem"),
        scratch.path("key.pem"),
        scratch.path("openssl.cnf"),
    );
    std::fs::write(
        &config,
        "[req]\ndistinguished_name=dn\nx509_extensions=ext\nprompt=no\n[dn]\nCN=localhost\n\
         [ext]\nsubjectAltName=DNS:localhost,IP:127.0.0.1\nbasicConstraints=critical,CA:FALSE\n",
    )
    .unwrap();
    let made = Command::new("openssl")
        .args([
            "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2",
        ])
        .arg("-config")
        .arg(&config)
        .arg("-keyout")
        .arg(&key)
        .arg("-out")
        .arg(&cert)
        .output()
        .expect("openssl is needed to make a test certificate");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    (cert, key)
}

// The engine.

type Answering = dyn Fn(&Compiled) -> Result<Rows, ExecuteError> + Send + Sync;

/// An engine that answers what a test tells it to.
pub struct StandIn {
    answer: Box<Answering>,
}

impl StandIn {
    pub fn new(
        answer: impl Fn(&Compiled) -> Result<Rows, ExecuteError> + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(StandIn {
            answer: Box::new(answer),
        })
    }

    /// Paid by line, as Presto would answer it.
    pub fn by_line() -> Arc<Self> {
        Self::new(by_line)
    }

    /// An engine that takes `wait` to answer.
    pub fn slow(wait: Duration) -> Arc<Self> {
        Self::new(move |compiled| {
            std::thread::sleep(wait);
            by_line(compiled)
        })
    }
}

impl Engines for StandIn {
    fn dialect(&self, data_source: &str) -> Option<DialectId> {
        (data_source == "warehouse").then_some(DialectId::Presto)
    }

    fn run(&self, _: &str, compiled: &Compiled, _: usize) -> Result<Rows, ExecuteError> {
        (self.answer)(compiled)
    }
}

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

// The services.

/// The two services in this process, on ports of the system's choosing.
pub struct Services {
    pub metric: String,
    pub catalogue: String,
}

/// Starts both services on `scratch` with `engine`, asking callers for
/// `TOKEN`; over TLS with `tls` as certificate and key files, or plain.
pub async fn services(
    scratch: &Scratch,
    engine: Arc<StandIn>,
    tls: Option<(&PathBuf, &PathBuf)>,
) -> Services {
    let identity = tls.map(|(cert, key)| {
        Identity::from_pem(std::fs::read(cert).unwrap(), std::fs::read(key).unwrap())
    });
    let scheme = if identity.is_some() { "https" } else { "http" };
    let host = if identity.is_some() {
        "localhost"
    } else {
        "127.0.0.1"
    };

    let metric = {
        let releases = Arc::new(pp_semantic_service::Releases::new(scratch.repository(), 8));
        let service = pp_semantic_service::grpc::Service::new(releases, engine, 4)
            .with_access(pp_semantic_service::grpc::Access::new(Some(TOKEN)).unwrap());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut server = Server::builder();
        if let Some(identity) = &identity {
            server = server
                .tls_config(ServerTlsConfig::new().identity(identity.clone()))
                .unwrap();
        }
        tokio::spawn(
            server
                .add_service(MetricServiceServer::new(service))
                .serve_with_incoming(tokio_stream::wrappers::TcpListenerStream::new(listener)),
        );
        format!("{scheme}://{host}:{port}")
    };
    let catalogue = {
        let releases = Arc::new(pp_semantic_catalogue_service::Releases::new(
            scratch.repository(),
            8,
        ));
        let service = pp_semantic_catalogue_service::grpc::Service::new(releases)
            .with_access(pp_semantic_catalogue_service::grpc::Access::new(Some(TOKEN)).unwrap());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut server = Server::builder();
        if let Some(identity) = &identity {
            server = server
                .tls_config(ServerTlsConfig::new().identity(identity.clone()))
                .unwrap();
        }
        tokio::spawn(
            server
                .add_service(CatalogueServiceServer::new(service))
                .serve_with_incoming(tokio_stream::wrappers::TcpListenerStream::new(listener)),
        );
        format!("{scheme}://{host}:{port}")
    };
    Services { metric, catalogue }
}

/// An address nothing listens on.
pub fn nowhere() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    format!("http://127.0.0.1:{port}")
}

// The identity provider.

/// What the provider answers an exchange of one code with.
pub struct Ticket {
    /// The S256 challenge the verifier has to match.
    pub challenge: String,
    /// The claims of the ID token, as the test wants them.
    pub claims: Value,
    /// Sign with a key the provider does not publish.
    pub other_key: bool,
}

struct ProviderState {
    tickets: HashMap<String, Ticket>,
    exchanges: Vec<HashMap<String, String>>,
}

/// A stand-in for an OpenID Connect provider: a configuration, one ES256
/// key, and a token endpoint that signs what a test told it to.
pub struct Provider {
    pub issuer: String,
    key: Arc<EcdsaKeyPair>,
    other: Arc<EcdsaKeyPair>,
    state: Arc<Mutex<ProviderState>>,
}

fn key_pair() -> EcdsaKeyPair {
    let random = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &random).unwrap();
    EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &random).unwrap()
}

/// The S256 challenge of a verifier.
pub fn challenge(verifier: &str) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest.as_ref())
}

/// Seconds since the epoch.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

impl Provider {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let issuer = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let provider = Provider {
            issuer: issuer.clone(),
            key: Arc::new(key_pair()),
            other: Arc::new(key_pair()),
            state: Arc::new(Mutex::new(ProviderState {
                tickets: HashMap::new(),
                exchanges: Vec::new(),
            })),
        };
        let (key, other, state) = (
            Arc::clone(&provider.key),
            Arc::clone(&provider.other),
            Arc::clone(&provider.state),
        );
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = serve_provider(stream, &issuer, &key, &other, &state);
            }
        });
        provider
    }

    /// The exchange of `code` answers with an ID token of `claims`, if the
    /// verifier matches `challenge`.
    pub fn ticket(&self, code: &str, ticket: Ticket) {
        self.state
            .lock()
            .unwrap()
            .tickets
            .insert(code.to_owned(), ticket);
    }

    /// The claims of a token this provider would issue for a person, for a login with `nonce`.
    pub fn claims(&self, nonce: &str) -> Value {
        json!({
            "iss": self.issuer,
            "aud": CLIENT_ID,
            "sub": "person-1",
            "name": "A Person",
            "exp": now() + 300,
            "iat": now(),
            "nonce": nonce,
        })
    }

    /// The forms posted to the token endpoint so far.
    pub fn exchanges(&self) -> Vec<HashMap<String, String>> {
        self.state.lock().unwrap().exchanges.clone()
    }
}

fn jwk(key: &EcdsaKeyPair) -> Value {
    // An uncompressed point: 0x04, x, y.
    let public = key.public_key().as_ref();
    json!({
        "kty": "EC",
        "crv": "P-256",
        "kid": "k1",
        "alg": "ES256",
        "use": "sig",
        "x": URL_SAFE_NO_PAD.encode(&public[1..33]),
        "y": URL_SAFE_NO_PAD.encode(&public[33..65]),
    })
}

fn jwt(key: &EcdsaKeyPair, claims: &Value) -> String {
    let header =
        URL_SAFE_NO_PAD.encode(json!({"alg": "ES256", "kid": "k1", "typ": "JWT"}).to_string());
    let payload = URL_SAFE_NO_PAD.encode(claims.to_string());
    let signed = format!("{header}.{payload}");
    let signature = key.sign(&SystemRandom::new(), signed.as_bytes()).unwrap();
    format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature.as_ref()))
}

/// One HTTP/1.1 request, read by hand: the method, the target, the headers
/// in lower case, and the body.
struct Received {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
    body: String,
}

fn read_request(stream: &mut std::net::TcpStream) -> Option<Received> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_owned();
    let target = parts.next()?.to_owned();
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':')?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    let length: usize = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).ok()?;
    Some(Received {
        method,
        target,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

fn write_response(stream: &mut std::net::TcpStream, status: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.shutdown(std::net::Shutdown::Both);
}

fn serve_provider(
    mut stream: std::net::TcpStream,
    issuer: &str,
    key: &EcdsaKeyPair,
    other: &EcdsaKeyPair,
    state: &Mutex<ProviderState>,
) -> Option<()> {
    let Received {
        method,
        target,
        headers,
        body,
    } = read_request(&mut stream)?;
    let path = target.split('?').next().unwrap_or("");
    let (status, answer) = match (method.as_str(), path) {
        ("GET", "/.well-known/openid-configuration") => (
            "200 OK",
            json!({
                "issuer": issuer,
                "authorization_endpoint": format!("{issuer}/authorize"),
                "token_endpoint": format!("{issuer}/token"),
                "jwks_uri": format!("{issuer}/keys"),
                "response_types_supported": ["code"],
                "id_token_signing_alg_values_supported": ["ES256"],
            }),
        ),
        ("GET", "/keys") => ("200 OK", json!({ "keys": [jwk(key)] })),
        ("POST", "/token") => {
            let expected = STANDARD.encode(format!("{CLIENT_ID}:{CLIENT_SECRET}"));
            let authorized = headers.iter().any(|(name, value)| {
                name == "authorization" && *value == format!("Basic {expected}")
            });
            let form: HashMap<String, String> = form_urlencoded::parse(body.as_bytes())
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect();
            let mut state = state.lock().unwrap();
            state.exchanges.push(form.clone());
            let code = form.get("code").cloned().unwrap_or_default();
            let verifier = form.get("code_verifier").cloned().unwrap_or_default();
            match state.tickets.remove(&code) {
                _ if !authorized => ("401 Unauthorized", json!({ "error": "invalid_client" })),
                Some(ticket)
                    if form.get("grant_type").map(String::as_str) == Some("authorization_code")
                        && challenge(&verifier) == ticket.challenge =>
                {
                    let signer = if ticket.other_key { other } else { key };
                    (
                        "200 OK",
                        json!({
                            "access_token": "an-access-token-the-gateway-drops",
                            "token_type": "Bearer",
                            "expires_in": 300,
                            "id_token": jwt(signer, &ticket.claims),
                        }),
                    )
                }
                _ => ("400 Bad Request", json!({ "error": "invalid_grant" })),
            }
        }
        _ => ("404 Not Found", json!({ "error": "not_found" })),
    };
    write_response(&mut stream, status, &answer.to_string());
    Some(())
}

// The browser.

/// What the gateway answered.
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    pub fn headers_named(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
            .collect()
    }

    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|_| panic!("not JSON: {:?}", self.body))
    }
}

/// A browser that keeps the cookies it is given and follows no redirect.
pub struct Browser {
    pub base: String,
    agent: ureq::Agent,
    cookies: Mutex<HashMap<String, String>>,
}

impl Browser {
    /// A browser at `base`, trusting `ca` for TLS where it is given.
    pub fn new(base: &str, ca: Option<&PathBuf>) -> Self {
        let mut config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(30)));
        if let Some(ca) = ca {
            let pem = std::fs::read(ca).unwrap();
            let cert = ureq::tls::Certificate::from_pem(&pem).unwrap();
            config = config.tls_config(
                ureq::tls::TlsConfig::builder()
                    .root_certs(ureq::tls::RootCerts::new_with_certs(&[cert]))
                    .build(),
            );
        }
        Browser {
            base: base.to_owned(),
            agent: config.build().new_agent(),
            cookies: Mutex::new(HashMap::new()),
        }
    }

    pub fn cookie(&self, name: &str) -> Option<String> {
        self.cookies.lock().unwrap().get(name).cloned()
    }

    pub fn set_cookie(&self, name: &str, value: &str) {
        self.cookies
            .lock()
            .unwrap()
            .insert(name.to_owned(), value.to_owned());
    }

    pub fn forget_cookies(&self) {
        self.cookies.lock().unwrap().clear();
    }

    fn cookie_header(&self) -> Option<String> {
        let cookies = self.cookies.lock().unwrap();
        (!cookies.is_empty()).then(|| {
            cookies
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("; ")
        })
    }

    fn keep(&self, reply: &Reply) {
        let mut cookies = self.cookies.lock().unwrap();
        for header in reply.headers_named("set-cookie") {
            let mut parts = header.split(';').map(str::trim);
            let Some((name, value)) = parts.next().and_then(|pair| pair.split_once('=')) else {
                continue;
            };
            let gone = parts.any(|attribute| attribute.eq_ignore_ascii_case("Max-Age=0"));
            if gone || value.is_empty() {
                cookies.remove(name);
            } else {
                cookies.insert(name.to_owned(), value.to_owned());
            }
        }
    }

    fn reply(&self, response: ureq::http::Response<ureq::Body>) -> Reply {
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_owned(),
                    value.to_str().unwrap_or("").to_owned(),
                )
            })
            .collect();
        let mut response = response;
        let body = response.body_mut().read_to_string().unwrap_or_default();
        let reply = Reply {
            status,
            headers,
            body,
        };
        self.keep(&reply);
        reply
    }

    pub fn get(&self, path: &str) -> Reply {
        let mut request = self.agent.get(format!("{}{path}", self.base));
        if let Some(cookie) = self.cookie_header() {
            request = request.header("cookie", &cookie);
        }
        self.reply(request.call().unwrap())
    }

    /// A `POST` with `body` as JSON, with the request header unless `plain`.
    pub fn post(&self, path: &str, body: &str, with_header: bool) -> Reply {
        let mut request = self
            .agent
            .post(format!("{}{path}", self.base))
            .header("content-type", "application/json");
        if with_header {
            request = request.header("x-ppcube-request", "1");
        }
        if let Some(cookie) = self.cookie_header() {
            request = request.header("cookie", &cookie);
        }
        self.reply(request.send(body.as_bytes()).unwrap())
    }
}

// The gateway.

/// The gateway as a process, with what it writes to its log.
pub struct Gateway {
    child: Child,
    pub address: String,
    pub metrics: Option<String>,
    log: Arc<Mutex<Vec<String>>>,
}

/// The arguments every test gateway has, on loopback and plain.
pub fn arguments(scratch: &Scratch, provider: &Provider, services: &Services) -> Vec<String> {
    [
        "--listen",
        "127.0.0.1:0",
        "--metrics-listen",
        "127.0.0.1:0",
        "--session-key-file",
        &scratch.text("session.key"),
        "--oidc-issuer",
        &provider.issuer,
        "--oidc-client-id",
        CLIENT_ID,
        "--oidc-client-secret-file",
        &scratch.text("oidc.client_secret"),
        "--redirect-uri",
        "http://localhost/auth/callback",
        "--metric-service",
        &services.metric,
        "--metric-token-file",
        &scratch.text("metric.token"),
        "--catalogue-service",
        &services.catalogue,
        "--catalogue-token-file",
        &scratch.text("catalogue.token"),
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect()
}

impl Gateway {
    /// Starts the gateway with `arguments`, and waits until it listens.
    pub fn start(arguments: &[String]) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ppcube-gateway"))
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let log = Arc::new(Mutex::new(Vec::new()));
        let stderr = child.stderr.take().unwrap();
        let kept = Arc::clone(&log);
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                kept.lock().unwrap().push(line);
            }
        });
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        let address = line
            .trim()
            .strip_prefix("listening ")
            .unwrap_or_else(|| {
                let _ = child.kill();
                let _ = child.wait();
                std::thread::sleep(Duration::from_millis(200));
                panic!("the gateway said {line:?}; log: {:?}", log.lock().unwrap())
            })
            .to_owned();
        let metrics = if arguments.iter().any(|a| a == "--metrics-listen") {
            let mut line = String::new();
            stdout.read_line(&mut line).unwrap();
            Some(
                line.trim()
                    .strip_prefix("metrics ")
                    .unwrap_or_else(|| panic!("{line:?}"))
                    .to_owned(),
            )
        } else {
            None
        };
        Gateway {
            child,
            address,
            metrics,
            log,
        }
    }

    /// Tries to start the gateway; what it said on failing to, if it failed.
    pub fn refused(arguments: &[String]) -> Option<String> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ppcube-gateway"))
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        if line.starts_with("listening ") {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        Some(String::from_utf8_lossy(&output.stderr).into_owned())
    }

    /// The gateway's URL for a browser; `host` where the certificate names one.
    pub fn url(&self, host: Option<&str>, scheme: &str) -> String {
        let port = self.address.rsplit(':').next().unwrap();
        format!("{scheme}://{}:{port}", host.unwrap_or("127.0.0.1"))
    }

    /// What the gateway logged so far, once at least `at_least` lines are there.
    pub fn log(&self, at_least: usize) -> Vec<String> {
        let started = Instant::now();
        loop {
            let lines = self.log.lock().unwrap().clone();
            if lines.len() >= at_least || started.elapsed() > Duration::from_secs(5) {
                return lines;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// What a scraper gets from the metrics port.
    pub fn scraped(&self, path: &str) -> String {
        let port = self
            .metrics
            .as_ref()
            .unwrap()
            .rsplit(':')
            .next()
            .unwrap()
            .to_owned();
        let mut stream = std::net::TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(stream, "GET {path} HTTP/1.1\r\nhost: localhost\r\n\r\n").unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Waits for the process to end, and says how.
    pub fn wait(mut self) -> std::process::ExitStatus {
        let status = self.child.wait().unwrap();
        // Dropping would kill a process that is gone; nothing is left to do.
        status
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Signs a browser in at `gateway` through `provider`: the login, then the
/// callback with a code the provider will exchange. The session cookie is
/// then in the browser.
pub fn sign_in(browser: &Browser, provider: &Provider) -> Reply {
    let sent = browser.get("/auth/login");
    assert_eq!(sent.status, 302, "{}", sent.body);
    let location = sent.header("location").unwrap();
    let query = url_query(location);
    let code = format!("code-{}", now());
    provider.ticket(
        &code,
        Ticket {
            challenge: query["code_challenge"].clone(),
            claims: provider.claims(&query["nonce"]),
            other_key: false,
        },
    );
    browser.get(&format!(
        "/auth/callback?code={code}&state={}",
        query["state"]
    ))
}

/// The query of a URL, by name.
pub fn url_query(url: &str) -> HashMap<String, String> {
    let query = url.split_once('?').map_or("", |(_, query)| query);
    form_urlencoded::parse(query.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}
