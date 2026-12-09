//! What the process refuses to start with, and why.

mod support;
use support::{arguments, services, Gateway, Provider, Scratch, StandIn};

fn without(args: &[String], flag: &str) -> Vec<String> {
    let at = args.iter().position(|a| a == flag).unwrap();
    let mut args = args.to_vec();
    args.drain(at..at + 2);
    args
}

fn with(args: &[String], flag: &str, value: &str) -> Vec<String> {
    let mut args = args.to_vec();
    match args.iter().position(|a| a == flag) {
        Some(at) => args[at + 1] = value.to_owned(),
        None => args.extend([flag.to_owned(), value.to_owned()]),
    }
    args
}

// scenario: P2-GW-007
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_process_refuses_what_it_cannot_serve_safely() {
    let scratch = Scratch::released();
    let provider = Provider::start();
    let services = services(&scratch, StandIn::by_line(), None).await;
    let args = arguments(&scratch, &provider, &services);
    scratch.write("short.key", "too-short\n");
    scratch.write("short.token", "short\n");
    scratch.write(
        "ca.pem",
        "-----BEGIN CERTIFICATE-----\nnot a certificate\n-----END CERTIFICATE-----\n",
    );

    let refused = |args: Vec<String>, said: &str| {
        let why = Gateway::refused(&args).unwrap_or_else(|| panic!("started with {args:?}"));
        assert!(why.contains(said), "{why}");
        assert!(why.contains("usage: ppcube-gateway"));
    };
    // Beyond loopback: TLS, and https everywhere.
    refused(with(&args, "--listen", "0.0.0.0:0"), "--tls-cert");
    refused(
        with(&args, "--oidc-issuer", "http://issuer.example"),
        "--oidc-issuer is https",
    );
    refused(
        with(&args, "--metric-service", "http://metric.example:50061"),
        "--metric-service is https",
    );
    refused(
        with(&args, "--redirect-uri", "http://app.example/cb"),
        "--redirect-uri is https",
    );
    // A service over https needs the authority that signed its certificate.
    refused(
        with(&args, "--catalogue-service", "https://127.0.0.1:1"),
        "--service-ca",
    );
    // Every secret is a file, long enough.
    refused(without(&args, "--session-key-file"), "--session-key-file");
    refused(
        with(&args, "--session-key-file", &scratch.text("short.key")),
        "32 characters",
    );
    refused(
        with(&args, "--metric-token-file", &scratch.text("short.token")),
        "16 characters",
    );
    refused(
        without(&args, "--oidc-client-secret-file"),
        "--oidc-client-secret-file",
    );
    // Options are checked as the services check them.
    refused(with(&args, "--session-hours", "0"), "must be positive");
    refused(with(&args, "--log", "verbose"), "--log is json or off");
    refused(
        with(&args, "--web-root", &scratch.text("nowhere")),
        "--web-root is not a directory",
    );
    refused(
        with(&args, "--tls-cert", &scratch.text("ca.pem")),
        "--tls-cert and --tls-key go together",
    );
    let mut odd = args.clone();
    odd.push("--surprise".to_owned());
    odd.push("1".to_owned());
    refused(odd, "is not an option");
    // And with everything in order it starts.
    let gateway = Gateway::start(&args);
    assert!(gateway.address.starts_with("127.0.0.1:"));
}
