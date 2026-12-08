//! The shipped deployment of the catalogue service, and what it is probed by.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

use pp_semantic_catalogue_service::grpc::wire::{
    self, catalogue_service_client::CatalogueServiceClient,
};
use tonic::transport::{Certificate, Channel, ClientTlsConfig};
use tonic::{Code, Request};

mod support;
use support::{Scratch, LINE, VERSION};

const TOKEN: &str = "catalogue-token-0123456789";

/// A self-signed certificate for `localhost`, made by the system's openssl.
fn certificate(scratch: &Scratch) -> (std::path::PathBuf, std::path::PathBuf) {
    let (cert, key, config) = (
        scratch.path("cert.pem"),
        scratch.path("key.pem"),
        scratch.path("openssl.cnf"),
    );
    // An end-entity certificate: rustls refuses a CA certificate presented by a server.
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

fn deploy(name: &str) -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/");
    std::fs::read_to_string(format!("{path}{name}"))
        .unwrap_or_else(|_| panic!("deploy/{name} is in the repository"))
}

/// The manifest's text, the command of its container and its arguments. The
/// list of arguments is one quoted string a line.
fn deployment() -> (String, String, Vec<String>) {
    let text = deploy("catalogue-service.yaml");
    let command = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("command: [\""))
        .and_then(|rest| rest.strip_suffix("\"]"))
        .expect("the container names its command")
        .to_owned();
    let arguments = text
        .lines()
        .skip_while(|line| line.trim() != "args:")
        .skip(1)
        .map_while(|line| line.trim().strip_prefix("- \""))
        .map(|rest| {
            rest.strip_suffix('"')
                .expect("a quoted argument")
                .to_owned()
        })
        .collect();
    (text, command, arguments)
}

/// A process stopped when the test ends, however it ends.
struct Child(std::process::Child);

impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts the service and gives the ports it says it listens on.
fn started(arguments: &[String]) -> (Child, String, String) {
    let mut child = Child(
        Command::new(env!("CARGO_BIN_EXE_ppcube-catalogue-service"))
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stdout = child.0.stdout.take().unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        for _ in 0..2 {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let _ = send.send(line);
        }
    });
    let announced = |prefix: &str| {
        let line = receive
            .recv_timeout(Duration::from_secs(15))
            .expect("the service starts with these arguments");
        let address = line
            .trim()
            .strip_prefix(prefix)
            .unwrap_or_else(|| panic!("{line:?}"))
            .to_owned();
        address.rsplit(':').next().unwrap().to_owned()
    };
    let port = announced("listening ");
    let metrics = announced("metrics ");
    (child, port, metrics)
}

/// What an orchestrator's probe and a scraper get.
fn scraped(port: &str, path: &str) -> String {
    let mut stream = std::net::TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(stream, "GET {path} HTTP/1.1\r\nhost: localhost\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

fn asked() -> wire::ListObjectsRequest {
    wire::ListObjectsRequest {
        release: Some(wire::Release {
            business_line: LINE.to_owned(),
            version: VERSION.to_owned(),
        }),
        kind: None,
    }
}

// scenario: P2-CAT-011
#[tokio::test]
async fn the_shipped_deployment_starts_replicas_that_serve_over_tls_and_drain() {
    let (manifest, command, arguments) = deployment();
    // Three replicas, replaced one at a time, never fewer than two.
    for stated in [
        "  replicas: 3\n",
        "      maxUnavailable: 1\n",
        "  minAvailable: 2\n",
        "kind: PodDisruptionBudget\n",
        "kind: Service\n",
        "runAsNonRoot: true",
        "readOnlyRootFilesystem: true",
    ] {
        assert!(manifest.contains(stated), "{stated}");
    }
    // The compile service's image and version, started as the third binary.
    assert_eq!(command, "/usr/local/bin/ppcube-catalogue-service");
    let dockerfile =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Dockerfile")).unwrap();
    assert!(dockerfile.contains(&format!(
        "COPY --from=build /ppcube-catalogue-service {command}\n"
    )));
    assert!(dockerfile.contains("ENTRYPOINT [\"/usr/local/bin/pp-cube-service\"]"));
    assert!(dockerfile.contains("-p pp-semantic-catalogue-service"));
    let image = |text: &str| -> String {
        text.lines()
            .find_map(|line| line.trim().strip_prefix("image: "))
            .unwrap()
            .to_owned()
    };
    assert_eq!(image(&manifest), image(&deploy("kubernetes.yaml")));
    assert!(image(&manifest).ends_with(concat!(":", env!("CARGO_PKG_VERSION"))));
    assert!(!manifest.contains(":latest"));
    // A secret of its own, which no other manifest names.
    assert!(manifest.contains("secretName: pp-cube-engine-catalogue"));
    for other in ["kubernetes.yaml", "metric-service.yaml"] {
        assert!(
            !deploy(other).contains("pp-cube-engine-catalogue"),
            "{other} names the catalogue service's secret"
        );
    }
    // The repository is mounted read-only, and nothing of an engine is named.
    assert!(manifest.contains("claimName: pp-cube-engine-models\n            readOnly: true"));
    assert!(!arguments.iter().any(|argument| argument == "--connections"));
    assert!(!manifest.contains("connections"));
    assert!(!manifest.contains("configMap:"));
    assert!(!manifest.contains("password"));

    let value = |flag: &str| {
        let at = arguments
            .iter()
            .position(|a| a == flag)
            .unwrap_or_else(|| panic!("{flag}"));
        arguments[at + 1].clone()
    };
    // The probe asks the metrics port, and the pod outlives the drain.
    assert_eq!(value("--metrics-listen"), "0.0.0.0:9102");
    assert!(manifest.contains("path: /metrics") && manifest.contains("containerPort: 9102"));
    let drain: u64 = value("--drain-seconds").parse().unwrap();
    let grace: u64 = manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix("terminationGracePeriodSeconds: "))
        .unwrap()
        .parse()
        .unwrap();
    assert!(grace > drain, "{grace} > {drain}");

    // The same arguments start the service. Only where they point changes:
    // the mounted files are made here, and the ports are the system's.
    let scratch = Scratch::released();
    let (cert, key) = certificate(&scratch);
    scratch.write("read.token", &format!("{TOKEN}\n"));
    let placed: Vec<String> = arguments
        .iter()
        .map(|argument| match argument.as_str() {
            "/etc/pp-cube-engine/tls.crt" => cert.display().to_string(),
            "/etc/pp-cube-engine/tls.key" => key.display().to_string(),
            "/etc/pp-cube-engine/read.token" => scratch.path("read.token").display().to_string(),
            "/var/lib/pp-cube-engine/repository" => scratch.0.display().to_string(),
            "0.0.0.0:50071" => "0.0.0.0:0".to_owned(),
            "0.0.0.0:9102" => "127.0.0.1:0".to_owned(),
            other => other.to_owned(),
        })
        .collect();
    // Every path of the manifest was one this test knows and made.
    assert!(!placed
        .iter()
        .any(|a| a.starts_with("/etc/pp-cube-engine") || a.starts_with("/var/lib/pp-cube-engine")));
    let (mut child, port, metrics) = started(&placed);

    // What the readiness probe asks.
    assert!(scraped(&metrics, "/metrics").starts_with("HTTP/1.1 200 OK\r\n"));

    // Encrypted, and a caller is asked for the token.
    let tls = ClientTlsConfig::new()
        .ca_certificate(Certificate::from_pem(std::fs::read(&cert).unwrap()))
        .domain_name("localhost");
    let channel = Channel::from_shared(format!("https://127.0.0.1:{port}"))
        .unwrap()
        .tls_config(tls)
        .unwrap()
        .connect()
        .await
        .unwrap();
    let mut client = CatalogueServiceClient::new(channel);
    assert_eq!(
        client.list_objects(asked()).await.unwrap_err().code(),
        Code::Unauthenticated
    );
    let mut request = Request::new(asked());
    request
        .metadata_mut()
        .insert("authorization", format!("Bearer {TOKEN}").parse().unwrap());
    let listed = client.list_objects(request).await.unwrap().into_inner();
    let Some(wire::list_objects_response::Result::Objects(objects)) = listed.result else {
        panic!("{listed:?}");
    };
    assert_eq!(objects.objects.len(), 38);

    // Kubernetes stops a pod with SIGTERM; the replica tells its callers,
    // lets them go and exits cleanly, well within the drain. The wait is off
    // this test's own thread, which the client's connection needs to hear
    // the service and close.
    let pid = child.0.id().to_string();
    assert!(Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .unwrap()
        .success());
    let started = std::time::Instant::now();
    let stopped = tokio::task::spawn_blocking(move || child.0.wait().unwrap())
        .await
        .unwrap();
    assert!(stopped.success(), "{stopped:?}");
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "{:?}",
        started.elapsed()
    );
    drop(client);
}
