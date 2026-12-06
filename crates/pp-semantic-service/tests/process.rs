//! The service as a process, asked over the network.

use std::process::Command;

use pp_semantic_service::grpc::health::{
    health_check_response::ServingStatus, health_client::HealthClient, HealthCheckRequest,
};
use pp_semantic_service::grpc::wire::{
    self, metric_service_client::MetricServiceClient, FailureKind,
};
use tonic::{Code, Request};

mod support;
use support::{assets, Process, Scratch, LINE, VERSION};

const PAID_BY_LINE: &str = r#"{"metric":"paid_losses","dimensions":["loss_line"]}"#;

fn asked() -> wire::QueryRequest {
    wire::QueryRequest {
        release: Some(wire::Release {
            business_line: LINE.to_owned(),
            version: VERSION.to_owned(),
        }),
        query_json: PAID_BY_LINE.to_owned(),
        request_id: String::new(),
    }
}

/// A connection file whose engine is a port nothing listens on.
fn nowhere() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    format!("data_sources:\n  warehouse:\n    engine: presto\n    url: http://{address}\n    user: u\n    catalog: memory\n")
}

// scenario: P2-SVC-006
#[tokio::test]
async fn the_process_serves_health_plans_and_says_which_step_failed() {
    let scratch = Scratch::released(&assets());
    let process = Process::start(&scratch, &nowhere(), &[]);
    let url = format!("http://{}", process.address);

    let mut health = HealthClient::connect(url.clone()).await.unwrap();
    for service in ["", "ppcube.metric.v1.MetricService"] {
        let status = health
            .check(HealthCheckRequest {
                service: service.to_owned(),
            })
            .await
            .unwrap()
            .into_inner()
            .status();
        assert_eq!(status, ServingStatus::Serving, "{service:?}");
    }
    let unknown = health
        .check(HealthCheckRequest {
            service: "ppcube.engine.v1.CubeEngine".to_owned(),
        })
        .await
        .unwrap_err();
    assert_eq!(unknown.code(), Code::NotFound);

    let mut client = MetricServiceClient::connect(url).await.unwrap();
    // A plan needs no engine.
    let checked = client.check(asked()).await.unwrap().into_inner();
    assert!(matches!(
        checked.result,
        Some(wire::check_response::Result::PlanJson(_))
    ));
    // Computing does, and none answers: the step, and nothing of an address.
    let computed = client.compute(asked()).await.unwrap().into_inner();
    let Some(wire::compute_response::Result::Failure(failure)) = computed.result else {
        panic!("{computed:?}");
    };
    assert_eq!(failure.kind(), FailureKind::Execute);
    assert_eq!(
        failure.message,
        "The statement gave no rows: the engine could not be reached"
    );
    let listed = client
        .list_metrics(wire::ListMetricsRequest {
            release: asked().release,
        })
        .await
        .unwrap()
        .into_inner();
    assert!(matches!(
        listed.result,
        Some(wire::list_metrics_response::Result::Metrics(_))
    ));
}

// scenario: P2-SVC-006
#[tokio::test]
async fn the_process_asks_for_its_token_and_refuses_to_start_unprotected() {
    let scratch = Scratch::released(&assets());
    let token = "a-token-of-sixteen-or-more";
    scratch.write("token", &format!("{token}\n"));
    let token_file = scratch.path("token").to_string_lossy().into_owned();
    let process = Process::start(&scratch, &nowhere(), &["--token-file", &token_file]);
    let mut client = MetricServiceClient::connect(format!("http://{}", process.address))
        .await
        .unwrap();
    assert_eq!(
        client.check(asked()).await.unwrap_err().code(),
        Code::Unauthenticated
    );
    let mut request = Request::new(asked());
    request
        .metadata_mut()
        .insert("authorization", format!("Bearer {token}").parse().unwrap());
    client.check(request).await.unwrap();

    // What does not start, and says why with the usage.
    let connections = scratch
        .path("connections.yaml")
        .to_string_lossy()
        .into_owned();
    let root = scratch.0.to_string_lossy().into_owned();
    let base = [
        "--repository",
        root.as_str(),
        "--connections",
        connections.as_str(),
    ];
    let refused = |arguments: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_ppcube-metric-service"))
            .args(arguments)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{arguments:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("usage:"), "{arguments:?}");
        error
    };
    // Beyond this host: encrypted, and every caller identified.
    let error = refused(&[&base[..], &["--listen", "0.0.0.0:0"]].concat());
    assert!(
        error.contains("needs --tls-cert, --tls-key and --token-file"),
        "{error}"
    );
    let error = refused(
        &[
            &base[..],
            &["--listen", "0.0.0.0:0", "--token-file", &token_file],
        ]
        .concat(),
    );
    assert!(error.contains("needs --tls-cert"), "{error}");
    refused(&base);
    refused(&["--listen", "127.0.0.1:0", "--repository", &root]);
    refused(
        &[
            &base[..],
            &["--listen", "127.0.0.1:0", "--max-computing", "0"],
        ]
        .concat(),
    );
    refused(
        &[
            &base[..],
            &["--listen", "127.0.0.1:0", "--tls-cert", &token_file],
        ]
        .concat(),
    );
    refused(&[&base[..], &["--listen", "127.0.0.1:0", "--force", "yes"]].concat());
    refused(&[
        "--listen",
        "127.0.0.1:0",
        "--repository",
        "/no/such/directory",
        "--connections",
        &connections,
    ]);
    // A secret written into the connection file stops the service, and is not repeated.
    scratch.write(
        "inline.yaml",
        &nowhere().replace(
            "    user: u\n",
            &format!(
                "    user: u\n    {}: s3cr3t-inline\n",
                ["pass", "word"].concat()
            ),
        ),
    );
    let inline = scratch.path("inline.yaml").to_string_lossy().into_owned();
    let error = refused(&[
        "--listen",
        "127.0.0.1:0",
        "--repository",
        &root,
        "--connections",
        &inline,
    ]);
    assert!(
        error.contains("a secret is not written in this file"),
        "{error}"
    );
    assert!(!error.contains("s3cr3t-inline"), "{error}");
}
