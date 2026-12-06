//! The service on running engines.
//!
//! Not run by `cargo test`: the engines have to be there, with the insurance
//! fixture of the execution manifests loaded. Name their URLs and run the
//! ignored tests:
//!
//! ```sh
//! PPCUBE_PRESTO_URL=http://127.0.0.1:8080 PPCUBE_DRUID_URL=http://127.0.0.1:8888 \
//!   cargo test -p pp-semantic-service --test engines -- --ignored
//! ```

use pp_semantic_release::AssetFile;
use pp_semantic_service::grpc::wire::{
    self, cell::Value as Cell, metric_service_client::MetricServiceClient,
};

mod support;
use support::{Process, Scratch, LINE, VERSION};

fn url(variable: &str) -> String {
    std::env::var(variable)
        .unwrap_or_else(|_| panic!("{variable} names the URL of the engine to test on"))
}

/// A process of the service, asked over the network, computes what the
/// execution cases expect of the same data.
async fn the_service_computes(files: &[AssetFile], connections: &str) {
    let scratch = Scratch::released(files);
    let process = Process::start(&scratch, connections, &[]);
    let mut client = MetricServiceClient::connect(format!("http://{}", process.address))
        .await
        .unwrap();
    let computed = client
        .compute(wire::QueryRequest {
            release: Some(wire::Release {
                business_line: LINE.to_owned(),
                version: VERSION.to_owned(),
            }),
            query_json: r#"{"metric":"paid_losses","dimensions":["loss_line"]}"#.to_owned(),
            request_id: String::new(),
        })
        .await
        .unwrap()
        .into_inner();
    let Some(wire::compute_response::Result::Answer(answer)) = computed.result else {
        panic!("{computed:?}");
    };
    let rows: Vec<(Cell, Cell)> = answer
        .rows
        .iter()
        .map(|row| {
            (
                row.cells[0].value.clone().unwrap(),
                row.cells[1].value.clone().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (Cell::Text("LIABILITY".to_owned()), Cell::Number(3400.0)),
            (Cell::Text("MOTOR".to_owned()), Cell::Number(5450.0)),
            (Cell::Text("PROPERTY".to_owned()), Cell::Number(300.0)),
        ]
    );
    let basis: serde_json::Value = serde_json::from_str(&answer.basis_json).unwrap();
    assert_eq!(basis["implementation"]["technical_metric"], "m_paid");
}

// scenario: P2-SVC-007
#[tokio::test]
#[ignore = "needs a running Presto with the fixture loaded; see the top of this file"]
async fn the_service_computes_on_presto() {
    let connections = format!(
        "data_sources:\n  warehouse:\n    engine: presto\n    url: {}\n    user: ppcube-test\n    catalog: memory\n",
        url("PPCUBE_PRESTO_URL")
    );
    the_service_computes(&support::assets(), &connections).await;
}

// scenario: P2-SVC-007
#[tokio::test]
#[ignore = "needs a running Druid with the fixture loaded; see the top of this file"]
async fn the_service_computes_on_druid() {
    let connections = format!(
        "data_sources:\n  warehouse:\n    engine: druid\n    url: {}\n    user: ppcube-test\n",
        url("PPCUBE_DRUID_URL")
    );
    // As a deployment on Druid writes its datasets: the datasource in the
    // schema `druid`, and the time column that every datasource has.
    let files: Vec<AssetFile> = support::assets()
        .into_iter()
        .map(|mut file| {
            file.text = file.text.replace("table: dw.", "table: druid.").replace(
                "- { name: paid_at, type: time, dimension: payment_date }",
                "- { name: paid_at, expr: \"{CUBE}.__time\", type: time, dimension: payment_date }",
            );
            file
        })
        .collect();
    the_service_computes(&files, &connections).await;
}
