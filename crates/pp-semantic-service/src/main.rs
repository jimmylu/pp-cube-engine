//! The metric service's host: listener, TLS, token, limits, health and drain.

use std::collections::BTreeMap;
use std::future::Future;
use std::io::Write;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use pp_semantic_execute::Connections;
use pp_semantic_release::Directory;
use pp_semantic_service::grpc::{
    health::health_server::HealthServer, wire::metric_service_server::MetricServiceServer, Access,
    HealthService, Service,
};
use pp_semantic_service::{Releases, Telemetry};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

type Failure = Box<dyn std::error::Error>;

const USAGE: &str = "\
usage: ppcube-metric-service --listen <address> --repository <directory> --connections <file>
                             [--tls-cert <file> --tls-key <file>] [--token-file <file>]
                             [--metrics-listen <address>]
                             [--max-computing <n>] [--max-releases <n>]
                             [--max-request-bytes <n>] [--drain-seconds <n>] [--log json|off]

Serves queries by business metric on the releases of the repository. Beyond
loopback, --listen needs --tls-cert, --tls-key and --token-file.
";

const OPTIONS: [&str; 12] = [
    "--listen",
    "--metrics-listen",
    "--repository",
    "--connections",
    "--tls-cert",
    "--tls-key",
    "--token-file",
    "--max-computing",
    "--max-releases",
    "--max-request-bytes",
    "--drain-seconds",
    "--log",
];

/// Answers `GET /metrics` with the Prometheus text format and nothing else.
/// Not encrypted and without a token: it says how many calls ended how, and
/// nothing of any of them. It is what an orchestrator probes.
async fn serve_metrics(listener: tokio::net::TcpListener, telemetry: Arc<Telemetry>) {
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            continue;
        };
        let telemetry = Arc::clone(&telemetry);
        tokio::spawn(async move {
            // A scrape is one small request; bound both its size and its time.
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
    let repository = required("--repository")?;
    if !std::path::Path::new(repository).is_dir() {
        return Err("--repository is not a directory".into());
    }
    // Where the engines are, and the accounts that ask them. A secret comes
    // from the environment or a file the connection file names.
    let connections = Connections::load(std::path::Path::new(required("--connections")?))?;
    let max_computing = number("--max-computing", 8)? as usize;
    let max_releases = number("--max-releases", 64)? as usize;
    let max_request_bytes = number("--max-request-bytes", 1024 * 1024)? as usize;
    let drain = Duration::from_secs(number("--drain-seconds", 30)?);
    let log = match options.get("--log").map_or("json", String::as_str) {
        "json" => true,
        "off" => false,
        _ => return Err("--log is json or off".into()),
    };
    let tls = match (options.get("--tls-cert"), options.get("--tls-key")) {
        (Some(cert), Some(key)) => Some(tonic::transport::Identity::from_pem(
            std::fs::read(cert)?,
            std::fs::read(key)?,
        )),
        (None, None) => None,
        _ => return Err("--tls-cert and --tls-key go together".into()),
    };
    // A token is the trimmed content of a file, so it is in no process listing.
    let token = options
        .get("--token-file")
        .map(|path| Ok::<_, Failure>(std::fs::read_to_string(path)?.trim().to_owned()))
        .transpose()?;
    let access = Access::new(token.as_deref())?;
    // Beyond loopback, the connection is encrypted and every caller identified.
    if !address.ip().is_loopback() && (tls.is_none() || !access.requires_token()) {
        return Err("a non-loopback --listen needs --tls-cert, --tls-key and --token-file".into());
    }

    let metrics_address: Option<SocketAddr> = options
        .get("--metrics-listen")
        .map(|text| text.parse())
        .transpose()?;

    let releases = Arc::new(Releases::new(Directory::new(repository), max_releases));
    let mut service =
        Service::new(releases, Arc::new(connections), max_computing).with_access(access);
    if log {
        service = service.with_log(|line| eprintln!("{line}"));
    }
    let telemetry = service.telemetry();
    let serving = Arc::new(AtomicBool::new(true));
    let health = HealthService::new(Arc::clone(&serving));

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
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

        let mut server = tonic::transport::Server::builder();
        if let Some(identity) = tls {
            server =
                server.tls_config(tonic::transport::ServerTlsConfig::new().identity(identity))?;
        }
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

        // On a signal: report NOT_SERVING, accept nothing new, let running
        // requests finish, and give up when the drain time is over.
        let (draining, drained) = tokio::sync::oneshot::channel::<()>();
        let serve = server
            .add_service(HealthServer::new(health))
            .add_service(
                MetricServiceServer::new(service).max_decoding_message_size(max_request_bytes),
            )
            .serve_with_incoming_shutdown(
                tokio_stream::wrappers::TcpListenerStream::new(listener),
                async move {
                    stop.await;
                    serving.store(false, Ordering::Relaxed);
                    let _ = draining.send(());
                },
            );
        tokio::select! {
            result = serve => result?,
            _ = async {
                let _ = drained.await;
                tokio::time::sleep(drain).await;
            } => return Err("requests were still running when the drain time ended".into()),
        }
        Ok::<_, Failure>(())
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
