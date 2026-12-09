//! The shipped deployment of the gateway, and what it is probed by.

#![cfg(unix)]

use std::process::Command;
use std::time::Duration;

use pp_semantic_gateway::session::{Key, Session, SESSION_COOKIE};

mod support;
use support::{
    certificate, now, services, Browser, Gateway, Scratch, StandIn, LINE, SESSION_KEY, VERSION,
};

fn deploy(name: &str) -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/");
    std::fs::read_to_string(format!("{path}{name}"))
        .unwrap_or_else(|_| panic!("deploy/{name} is in the repository"))
}

/// The manifest's text, the command of its container and its arguments. The
/// list of arguments is one quoted string a line.
fn deployment() -> (String, String, Vec<String>) {
    let text = deploy("gateway.yaml");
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

// scenario: P2-GW-008
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_shipped_deployment_starts() {
    let (manifest, command, arguments) = deployment();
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
    // The same image as the other three, started as the fourth binary.
    assert_eq!(command, "/usr/local/bin/ppcube-gateway");
    let dockerfile =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Dockerfile")).unwrap();
    assert!(dockerfile.contains(&format!("COPY --from=build /ppcube-gateway {command}\n")));
    assert!(dockerfile.contains("-p pp-semantic-gateway"));
    assert!(dockerfile.contains("ENTRYPOINT [\"/usr/local/bin/pp-cube-service\"]"));
    let image = |text: &str| -> String {
        text.lines()
            .find_map(|line| line.trim().strip_prefix("image: "))
            .unwrap()
            .to_owned()
    };
    assert_eq!(image(&manifest), image(&deploy("kubernetes.yaml")));
    assert!(image(&manifest).ends_with(concat!(":", env!("CARGO_PKG_VERSION"))));
    assert!(!manifest.contains(":latest"));
    // A secret of its own, which no other manifest names; neither an engine
    // nor the repository.
    assert!(manifest.contains("secretName: pp-cube-engine-gateway\n"));
    for other in [
        "kubernetes.yaml",
        "metric-service.yaml",
        "catalogue-service.yaml",
    ] {
        assert!(
            !deploy(other).contains("pp-cube-engine-gateway"),
            "{other} names the gateway's secret"
        );
    }
    for absent in [
        "claimName",
        "/var/lib/pp-cube-engine",
        "connections",
        "password",
        "--web-root",
    ] {
        assert!(!manifest.contains(absent), "{absent}");
    }
    // The two services by their cluster names, over TLS.
    assert!(manifest.contains("\"https://pp-cube-engine-metric:50061\""));
    assert!(manifest.contains("\"https://pp-cube-engine-catalogue:50071\""));
    let value = |flag: &str| {
        let at = arguments
            .iter()
            .position(|a| a == flag)
            .unwrap_or_else(|| panic!("{flag}"));
        arguments[at + 1].clone()
    };
    assert_eq!(value("--metrics-listen"), "0.0.0.0:9103");
    assert!(manifest.contains("path: /metrics") && manifest.contains("containerPort: 9103"));
    let drain: u64 = value("--drain-seconds").parse().unwrap();
    let compute: u64 = value("--compute-seconds").parse().unwrap();
    let grace: u64 = manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix("terminationGracePeriodSeconds: "))
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        grace > drain && drain >= compute,
        "{grace} > {drain} >= {compute}"
    );

    // The same arguments start the gateway, in front of the two services
    // over TLS. Only where they point changes: the mounted files are made
    // here, the ports are the system's, and the services are these.
    let scratch = Scratch::released();
    let (cert, key) = certificate(&scratch);
    let services = services(&scratch, StandIn::by_line(), Some((&cert, &key))).await;
    let placed: Vec<String> = arguments
        .iter()
        .map(|argument| match argument.as_str() {
            "/etc/pp-cube-engine/tls.crt" => cert.display().to_string(),
            "/etc/pp-cube-engine/tls.key" => key.display().to_string(),
            "/etc/pp-cube-engine/ca/ca.crt" => cert.display().to_string(),
            "/etc/pp-cube-engine/session.key" => scratch.text("session.key"),
            "/etc/pp-cube-engine/oidc.client_secret" => scratch.text("oidc.client_secret"),
            "/etc/pp-cube-engine/metric.token" => scratch.text("metric.token"),
            "/etc/pp-cube-engine/catalogue.token" => scratch.text("catalogue.token"),
            "https://pp-cube-engine-metric:50061" => services.metric.clone(),
            "https://pp-cube-engine-catalogue:50071" => services.catalogue.clone(),
            "0.0.0.0:8443" => "0.0.0.0:0".to_owned(),
            "0.0.0.0:9103" => "127.0.0.1:0".to_owned(),
            other => other.to_owned(),
        })
        .collect();
    assert!(!placed.iter().any(|a| a.starts_with("/etc/pp-cube-engine")));
    let gateway = Gateway::start(&placed);

    // What the readiness probe asks.
    assert!(gateway
        .scraped("/metrics")
        .starts_with("HTTP/1.1 200 OK\r\n"));

    // Encrypted; a request without a session is 401, and a signed-in request
    // reaches the catalogue over TLS. The session is one the key seals: the
    // provider the manifest names is not reachable from here.
    let browser = Browser::new(&gateway.url(Some("localhost"), "https"), Some(&cert));
    assert_eq!(browser.get("/api/v1/session").status, 401);
    let session = Session {
        sub: "person-1".to_owned(),
        name: "A Person".to_owned(),
        iss: "https://issuer.example".to_owned(),
        iat: now(),
        exp: now() + 3600,
    };
    let key = Key::from_text(SESSION_KEY).unwrap();
    browser.set_cookie(SESSION_COOKIE, &key.seal(SESSION_COOKIE, &session));
    let objects = browser.get(&format!("/api/v1/lines/{LINE}/releases/{VERSION}/objects"));
    assert_eq!(objects.status, 200, "{}", objects.body);
    assert_eq!(objects.json()["objects"].as_array().unwrap().len(), 29);
    let metrics = browser.get(&format!("/api/v1/lines/{LINE}/releases/{VERSION}/metrics"));
    assert_eq!(metrics.status, 200, "{}", metrics.body);

    // Kubernetes stops a pod with SIGTERM; the replica lets its requests go
    // and exits cleanly, well within the drain.
    let pid = gateway.pid().to_string();
    assert!(Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .unwrap()
        .success());
    let started = std::time::Instant::now();
    let stopped = tokio::task::spawn_blocking(move || gateway.wait())
        .await
        .unwrap();
    assert!(stopped.success(), "{stopped:?}");
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "{:?}",
        started.elapsed()
    );
}
