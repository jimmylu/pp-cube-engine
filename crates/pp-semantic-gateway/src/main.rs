//! The browser gateway's host: listener, TLS, the provider, the two services,
//! the metrics endpoint and the drain.

use std::collections::BTreeMap;
use std::future::Future;
use std::io::Write;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder;
use hyper_util::server::graceful::GracefulShutdown;
use hyper_util::service::TowerToHyperService;
use pp_semantic_gateway::oidc::Provider;
use pp_semantic_gateway::routes::{router, Gateway};
use pp_semantic_gateway::session::Key;
use pp_semantic_gateway::upstream::{address_parts, Service, Upstreams};
use pp_semantic_gateway::Telemetry;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::TlsAcceptor;

type Failure = Box<dyn std::error::Error>;

const USAGE: &str = "\
usage: ppcube-gateway --listen <address> --session-key-file <file>
                      --oidc-issuer <url> --oidc-client-id <id>
                      --oidc-client-secret-file <file> --redirect-uri <url>
                      --metric-service <url> --metric-token-file <file>
                      --catalogue-service <url> --catalogue-token-file <file>
                      [--service-ca <file>] [--tls-cert <file> --tls-key <file>]
                      [--metrics-listen <address>] [--web-root <directory>]
                      [--session-hours <n>] [--call-seconds <n>] [--compute-seconds <n>]
                      [--drain-seconds <n>] [--log json|off]

Signs a browser in through an OpenID Connect provider, keeps the session as a
cookie, and offers the metric service and the catalogue service over JSON.
Beyond loopback, --listen needs --tls-cert and --tls-key, and the issuer,
the redirect URI and both services are https. A service over https needs
--service-ca.
";

const OPTIONS: [&str; 20] = [
    "--listen",
    "--metrics-listen",
    "--tls-cert",
    "--tls-key",
    "--session-key-file",
    "--session-hours",
    "--oidc-issuer",
    "--oidc-client-id",
    "--oidc-client-secret-file",
    "--redirect-uri",
    "--metric-service",
    "--metric-token-file",
    "--catalogue-service",
    "--catalogue-token-file",
    "--service-ca",
    "--call-seconds",
    "--compute-seconds",
    "--web-root",
    "--drain-seconds",
    "--log",
];

/// Answers `GET /metrics` with the Prometheus text format and nothing else.
/// Not encrypted and without a session: it says how many requests ended how,
/// and nothing of any of them. It is what an orchestrator probes.
async fn serve_metrics(listener: tokio::net::TcpListener, telemetry: Arc<Telemetry>) {
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            continue;
        };
        let telemetry = Arc::clone(&telemetry);
        tokio::spawn(async move {
            let exchange = async {
                let mut request = Vec::new();
                let mut chunk = [0u8; 1024];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") && request.len() < 8192 {
                    match stream.read(&mut chunk).await {
                        Ok(0) | Err(_) => break,
                        Ok(read) => request.extend_from_slice(&chunk[..read]),
                    }
                }
                let (status, body) = if request.starts_with(b"GET /metrics ") {
                    ("200 OK", telemetry.render())
                } else {
                    ("404 Not Found", String::new())
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: text/plain; version=0.0.4\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes()).await;
                let _ = stream.shutdown().await;
            };
            let _ = tokio::time::timeout(Duration::from_secs(5), exchange).await;
        });
    }
}

/// A secret is the trimmed content of a file, so it is in no process listing.
fn secret(path: &str, what: &str) -> Result<String, Failure> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("{what} could not be read: {error}"))?;
    let text = text.trim();
    if text.len() < 16 || !text.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
        return Err(format!("{what} is at least 16 characters of visible ASCII").into());
    }
    Ok(text.to_owned())
}

fn tls_acceptor(cert: &str, key: &str) -> Result<TlsAcceptor, Failure> {
    let certs = CertificateDer::pem_file_iter(cert)
        .map_err(|error| format!("--tls-cert could not be read: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("--tls-cert is not PEM: {error}"))?;
    let key = PrivateKeyDer::from_pem_file(key)
        .map_err(|error| format!("--tls-key is not a PEM private key: {error}"))?;
    let mut config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()?
    .with_no_client_auth()
    .with_single_cert(certs, key)?;
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(TlsAcceptor::from(Arc::new(config)))
}

fn run() -> Result<(), Failure> {
    let mut args = std::env::args().skip(1);
    let mut options = BTreeMap::new();
    while let Some(key) = args.next() {
        if !OPTIONS.contains(&key.as_str()) {
            return Err(format!("`{key}` is not an option").into());
        }
        let value = args.next().ok_or("an option has no value")?;
        if value.trim().is_empty()
            || value.starts_with("--")
            || options.insert(key, value).is_some()
        {
            return Err("an option has a blank value or is given twice".into());
        }
    }
    let required = |name: &str| -> Result<&String, Failure> {
        options
            .get(name)
            .ok_or_else(|| format!("`{name}` is expected").into())
    };
    let number = |name: &str, default: u64| -> Result<u64, Failure> {
        let value = options.get(name).map_or(Ok(default), |text| text.parse())?;
        if value == 0 {
            return Err(format!("{name} must be positive").into());
        }
        Ok(value)
    };
    let address: SocketAddr = required("--listen")?.parse()?;
    let loopback = address.ip().is_loopback();
    let session_hours = number("--session-hours", 8)?;
    let call = Duration::from_secs(number("--call-seconds", 15)?);
    let compute = Duration::from_secs(number("--compute-seconds", 90)?);
    let drain = Duration::from_secs(number("--drain-seconds", 30)?);
    let log = match options.get("--log").map_or("json", String::as_str) {
        "json" => true,
        "off" => false,
        _ => return Err("--log is json or off".into()),
    };
    let tls = match (options.get("--tls-cert"), options.get("--tls-key")) {
        (Some(cert), Some(key)) => Some(tls_acceptor(cert, key)?),
        (None, None) => None,
        _ => return Err("--tls-cert and --tls-key go together".into()),
    };
    if !loopback && tls.is_none() {
        return Err("a non-loopback --listen needs --tls-cert and --tls-key".into());
    }

    // Beyond loopback every address the gateway speaks to or sends a browser to is https.
    let https_or_loopback = |name: &str| -> Result<&String, Failure> {
        let value = required(name)?;
        let (scheme, host) =
            address_parts(value).ok_or_else(|| format!("{name} is http://host or https://host"))?;
        let host_is_loopback = host == "localhost"
            || host
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback());
        if scheme != "https" && !(loopback && host_is_loopback) {
            return Err(format!("{name} is https beyond loopback").into());
        }
        Ok(value)
    };
    let issuer = https_or_loopback("--oidc-issuer")?;
    let redirect_uri = https_or_loopback("--redirect-uri")?;
    let metric_address = https_or_loopback("--metric-service")?;
    let catalogue_address = https_or_loopback("--catalogue-service")?;
    let client_id = required("--oidc-client-id")?;
    let client_secret = secret(
        required("--oidc-client-secret-file")?,
        "--oidc-client-secret-file",
    )?;
    let key = Key::from_text(&std::fs::read_to_string(required("--session-key-file")?)?)?;
    let ca = options
        .get("--service-ca")
        .map(|path| {
            std::fs::read(path).map_err(|error| format!("--service-ca could not be read: {error}"))
        })
        .transpose()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    // A client's channel belongs to the runtime, lazy as it is.
    let (metric, catalogue) = {
        let _entered = runtime.enter();
        (
            Service::new(
                metric_address,
                ca.as_deref(),
                &secret(required("--metric-token-file")?, "--metric-token-file")?,
            )?,
            Service::new(
                catalogue_address,
                ca.as_deref(),
                &secret(
                    required("--catalogue-token-file")?,
                    "--catalogue-token-file",
                )?,
            )?,
        )
    };
    let web_root = options
        .get("--web-root")
        .map(PathBuf::from)
        .map(|root| {
            if root.is_dir() {
                Ok(root)
            } else {
                Err("--web-root is not a directory")
            }
        })
        .transpose()?;
    let metrics_address: Option<SocketAddr> = options
        .get("--metrics-listen")
        .map(|text| text.parse())
        .transpose()?;

    let telemetry = Arc::new(Telemetry::default());
    let gateway = Gateway {
        key,
        provider: Provider::new(issuer, client_id, &client_secret, redirect_uri),
        upstreams: Upstreams {
            metric,
            catalogue,
            call,
            compute,
        },
        session_hours,
        web_root,
        telemetry: Arc::clone(&telemetry),
        log: log.then(|| Box::new(|line: String| eprintln!("{line}")) as Box<_>),
    };
    let app = router(gateway);

    runtime.block_on(async move {
        // Install the handlers before announcing readiness, including an immediate signal.
        let mut interrupt = Box::pin(tokio::signal::ctrl_c());
        std::future::poll_fn(|cx| match interrupt.as_mut().poll(cx) {
            std::task::Poll::Pending => std::task::Poll::Ready(Ok(())),
            std::task::Poll::Ready(result) => std::task::Poll::Ready(result),
        })
        .await?;
        #[cfg(unix)]
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
        let stop = async move {
            #[cfg(unix)]
            tokio::select! {
                _ = interrupt => {}
                _ = terminate.recv() => {}
            }
            #[cfg(not(unix))]
            let _ = interrupt.await;
        };
        tokio::pin!(stop);

        let listener = tokio::net::TcpListener::bind(address).await?;
        let metrics_listener = match metrics_address {
            Some(address) => Some(tokio::net::TcpListener::bind(address).await?),
            None => None,
        };
        println!("listening {}", listener.local_addr()?);
        if let Some(listener) = metrics_listener {
            println!("metrics {}", listener.local_addr()?);
            tokio::spawn(serve_metrics(listener, telemetry));
        }
        std::io::stdout().flush()?;

        // On a signal: accept nothing new, let running requests finish, and
        // give up when the drain time is over.
        let builder = Builder::new(TokioExecutor::new());
        let graceful = GracefulShutdown::new();
        loop {
            tokio::select! {
                accepted = listener.accept() => {
                    let Ok((stream, _)) = accepted else { continue };
                    let service = TowerToHyperService::new(app.clone());
                    let builder = builder.clone();
                    let watcher = graceful.watcher();
                    let tls = tls.clone();
                    tokio::spawn(async move {
                        match tls {
                            Some(acceptor) => {
                                let Ok(stream) = acceptor.accept(stream).await else { return };
                                let connection = builder.serve_connection(TokioIo::new(stream), service).into_owned();
                                let _ = watcher.watch(connection).await;
                            }
                            None => {
                                let connection = builder.serve_connection(TokioIo::new(stream), service).into_owned();
                                let _ = watcher.watch(connection).await;
                            }
                        }
                    });
                }
                _ = &mut stop => break,
            }
        }
        drop(listener);
        tokio::select! {
            _ = graceful.shutdown() => Ok(()),
            _ = tokio::time::sleep(drain) => {
                Err::<(), Failure>("requests were still running when the drain time ended".into())
            }
        }
    })
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n\n{USAGE}");
            std::process::ExitCode::from(2)
        }
    }
}
