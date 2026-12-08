//! The service as a process, asked over the network.

use std::process::Command;

use pp_semantic_catalogue_service::grpc::health::{
    health_check_response::ServingStatus, health_client::HealthClient, HealthCheckRequest,
};
use pp_semantic_catalogue_service::grpc::wire::{
    self, catalogue_service_client::CatalogueServiceClient, AssetKind,
};
use tonic::{Code, Request};

mod support;
use support::{Process, Scratch, LINE, VERSION};

fn asked() -> wire::ListObjectsRequest {
    wire::ListObjectsRequest {
        release: Some(wire::Release {
            business_line: LINE.to_owned(),
            version: VERSION.to_owned(),
        }),
        kind: None,
    }
}

// scenario: P2-CAT-010
#[tokio::test]
async fn the_process_serves_health_and_the_catalogue_over_the_network() {
    let scratch = Scratch::released();
    // It prints its address when it listens: that is what `start` read.
    let process = Process::start(&scratch, &[]);
    let url = format!("http://{}", process.address);

    let mut health = HealthClient::connect(url.clone()).await.unwrap();
    for service in ["", "ppcube.catalogue.v1.CatalogueService"] {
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
            service: "ppcube.metric.v1.MetricService".to_owned(),
        })
        .await
        .unwrap_err();
    assert_eq!(unknown.code(), Code::NotFound);

    let mut client = CatalogueServiceClient::connect(url).await.unwrap();
    let listed = client.list_objects(asked()).await.unwrap().into_inner();
    let Some(wire::list_objects_response::Result::Objects(objects)) = listed.result else {
        panic!("{listed:?}");
    };
    assert_eq!(objects.objects.len(), 38);
    let object = client
        .get_object(wire::GetObjectRequest {
            release: asked().release,
            kind: AssetKind::Dataset.into(),
            id: "claim_payments".to_owned(),
        })
        .await
        .unwrap()
        .into_inner();
    let Some(wire::get_object_response::Result::Object(object)) = object.result else {
        panic!("{object:?}");
    };
    assert!(
        object.definition_text.starts_with("id: claim_payments\n"),
        "{}",
        object.definition_text
    );
}

// scenario: P2-CAT-010
#[tokio::test]
async fn the_process_asks_for_its_token_and_refuses_to_start_unprotected() {
    let scratch = Scratch::released();
    let token = "a-token-of-sixteen-or-more";
    scratch.write("token", &format!("{token}\n"));
    let token_file = scratch.path("token").to_string_lossy().into_owned();
    let process = Process::start(&scratch, &["--token-file", &token_file]);
    let mut client = CatalogueServiceClient::connect(format!("http://{}", process.address))
        .await
        .unwrap();
    assert_eq!(
        client.list_objects(asked()).await.unwrap_err().code(),
        Code::Unauthenticated
    );
    let mut request = Request::new(asked());
    request
        .metadata_mut()
        .insert("authorization", format!("Bearer {token}").parse().unwrap());
    client.list_objects(request).await.unwrap();

    // What does not start, and says why with the usage.
    let root = scratch.0.to_string_lossy().into_owned();
    let refused = |arguments: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_ppcube-catalogue-service"))
            .args(arguments)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{arguments:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("usage:"), "{arguments:?}");
        error
    };
    // Beyond this host: encrypted, and every caller identified.
    let error = refused(&["--listen", "0.0.0.0:0", "--repository", &root]);
    assert!(
        error.contains("needs --tls-cert, --tls-key and --token-file"),
        "{error}"
    );
    let error = refused(&[
        "--listen",
        "0.0.0.0:0",
        "--repository",
        &root,
        "--token-file",
        &token_file,
    ]);
    assert!(error.contains("needs --tls-cert"), "{error}");
    // Without its repository, or its address.
    refused(&["--listen", "127.0.0.1:0"]);
    refused(&["--repository", &root]);
    refused(&[
        "--listen",
        "127.0.0.1:0",
        "--repository",
        &root,
        "--max-releases",
        "0",
    ]);
    refused(&[
        "--listen",
        "127.0.0.1:0",
        "--repository",
        &root,
        "--tls-cert",
        &token_file,
    ]);
    refused(&[
        "--listen",
        "127.0.0.1:0",
        "--repository",
        &root,
        "--force",
        "yes",
    ]);
    refused(&[
        "--listen",
        "127.0.0.1:0",
        "--repository",
        "/no/such/directory",
    ]);
}
