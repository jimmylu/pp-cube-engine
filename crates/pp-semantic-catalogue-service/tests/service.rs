//! The service's calls, with no network.

use std::sync::{Arc, Mutex};

use pp_semantic_catalogue_service::grpc::wire::{
    self, catalogue_service_server::CatalogueService, AssetKind, FailureKind, GeneratedKind,
    ModelFileKind, NodeKind, ReferenceKind, RefusalCode,
};
use pp_semantic_catalogue_service::grpc::Access;
use pp_semantic_catalogue_service::Releases;
use serde_json::Value;
use tonic::{Code, Request};

mod support;
use support::{examples, service, Scratch, LINE, VERSION};

fn release(version: &str) -> Option<wire::Release> {
    Some(wire::Release {
        business_line: LINE.to_owned(),
        version: version.to_owned(),
    })
}

fn listed(kind: Option<wire::AssetKind>) -> Request<wire::ListObjectsRequest> {
    Request::new(wire::ListObjectsRequest {
        release: release(VERSION),
        kind: kind.map(Into::into),
    })
}

// scenario: P2-CAT-001
#[tokio::test]
async fn list_objects_answers_with_the_tree_and_with_the_assets_of_one_kind() {
    let scratch = Scratch::released();
    let service = service(&scratch);

    let response = service
        .list_objects(listed(None))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::list_objects_response::Result::Objects(objects)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(objects.objects.len(), 38);
    let first = &objects.objects[0];
    assert_eq!(
        (
            first.kind(),
            first.id.as_str(),
            first.version,
            first.name.as_deref(),
            first.owner.as_deref()
        ),
        (
            AssetKind::Dimension,
            "accounting_date",
            1,
            Some("Accounting date"),
            None
        )
    );
    let last = objects.objects.last().unwrap();
    assert_eq!(
        (last.kind(), last.id.as_str(), last.name.as_deref()),
        (AssetKind::Baseline, "finance_monthly_2026", None)
    );
    // The order of the chain, each kind gathered.
    let rank = |kind: AssetKind| {
        [
            AssetKind::Dimension,
            AssetKind::Dataset,
            AssetKind::AnalysisView,
            AssetKind::BusinessMetric,
            AssetKind::TechnicalMetric,
            AssetKind::Baseline,
        ]
        .iter()
        .position(|other| *other == kind)
        .unwrap()
    };
    let ranks: Vec<usize> = objects
        .objects
        .iter()
        .map(|object| rank(object.kind()))
        .collect();
    assert!(ranks.windows(2).all(|pair| pair[0] <= pair[1]), "{ranks:?}");

    let generated = |kind: AssetKind, id: &str| {
        let object = objects
            .objects
            .iter()
            .find(|object| object.kind() == kind && object.id == id)
            .unwrap_or_else(|| panic!("{id}"));
        let generated = object.generated.as_ref().unwrap();
        (
            generated.kind(),
            generated.name.as_deref().map(str::to_owned),
            generated.file.as_deref().map(str::to_owned),
        )
    };
    assert_eq!(
        generated(AssetKind::Dataset, "claim_payments"),
        (
            GeneratedKind::Cube,
            Some("claim_payments".to_owned()),
            Some("property/claims/models/v1/cubes/claim_payments.yml".to_owned())
        )
    );
    assert_eq!(
        generated(AssetKind::AnalysisView, "claims_overview"),
        (
            GeneratedKind::View,
            Some("claims_overview".to_owned()),
            Some("property/claims/models/v1/views/claims_overview.yml".to_owned())
        )
    );
    assert_eq!(
        generated(AssetKind::TechnicalMetric, "tm_paid_total"),
        (
            GeneratedKind::Measure,
            Some("claims_overview.tm_paid_total".to_owned()),
            Some("property/claims/models/v1/views/claims_overview.yml".to_owned())
        )
    );
    assert_eq!(
        generated(AssetKind::Dimension, "region").0,
        GeneratedKind::None
    );
    assert_eq!(
        generated(AssetKind::BusinessMetric, "paid_total").0,
        GeneratedKind::None
    );
    assert_eq!(
        generated(AssetKind::Baseline, "finance_monthly_2026").0,
        GeneratedKind::None
    );

    // Of one kind: the assets of that kind alone.
    let response = service
        .list_objects(listed(Some(AssetKind::Dataset)))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::list_objects_response::Result::Objects(datasets)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(datasets.objects.len(), 5);
    assert!(datasets
        .objects
        .iter()
        .all(|object| object.kind() == AssetKind::Dataset));
}

// scenario: P2-CAT-002
#[tokio::test]
async fn get_object_answers_with_the_file_the_document_and_what_is_derived() {
    let scratch = Scratch::released_with_report();
    let service = service(&scratch);
    let get = |version: &str, kind: wire::AssetKind, id: &str| {
        service.get_object(Request::new(wire::GetObjectRequest {
            release: release(version),
            kind: kind.into(),
            id: id.to_owned(),
        }))
    };
    let released = examples()
        .into_iter()
        .find(|file| file.path == "datasets/claim_payments.yaml")
        .unwrap()
        .text;

    let response = get(VERSION, AssetKind::Dataset, "claim_payments")
        .await
        .unwrap()
        .into_inner();
    let Some(wire::get_object_response::Result::Object(object)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(
        object.file,
        "property/claims/releases/v1/assets/datasets/claim_payments.yaml"
    );
    assert!(object.digest.starts_with("sha256:"));
    assert_eq!(object.definition_text, released);
    let document: Value = serde_json::from_str(&object.definition_json).unwrap();
    assert_eq!(document["id"], "claim_payments");
    assert_eq!(document["table"], "dw.ins_claim_payment");
    let facts: Value = serde_json::from_str(&object.facts_json).unwrap();
    let field = |name: &str| {
        facts["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["name"] == name)
            .unwrap()
            .clone()
    };
    assert_eq!(field("paid_at")["dimension"], "accounting_date");
    assert_eq!(field("paid_at")["columns"], serde_json::json!(["paid_at"]));
    assert_eq!(
        field("payee_id")["columns"],
        serde_json::json!(["payee_id"])
    );
    let summary = object.summary.as_ref().unwrap();
    assert_eq!(summary.kind(), AssetKind::Dataset);
    // The report's entries about this object.
    let checks: Value = serde_json::from_str(object.checks_json.as_deref().unwrap()).unwrap();
    let ids: Vec<&str> = checks
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["grain:claim_payments", "join:claim_payments.claims"]);

    // A technical metric: what it computes and the measure it generates.
    let response = get(VERSION, AssetKind::TechnicalMetric, "tm_indemnity_severity")
        .await
        .unwrap()
        .into_inner();
    let Some(wire::get_object_response::Result::Object(object)) = response.result else {
        panic!("{response:?}");
    };
    let facts: Value = serde_json::from_str(&object.facts_json).unwrap();
    assert!(facts["effective_definition"].is_string());
    assert_eq!(facts["differences"], serde_json::json!([]));
    assert_eq!(facts["member"], "claims_overview.tm_indemnity_severity");
    let checks: Value = serde_json::from_str(object.checks_json.as_deref().unwrap()).unwrap();
    assert_eq!(checks[0]["id"], "baseline:tm_indemnity_severity");

    // A dimension: nothing beyond its document.
    let response = get(VERSION, AssetKind::Dimension, "region")
        .await
        .unwrap()
        .into_inner();
    let Some(wire::get_object_response::Result::Object(object)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(object.facts_json, "{}");
    assert_eq!(object.checks_json.as_deref(), Some("[]"));

    // In a release that kept no report, the entries are absent.
    let response = get("v2", AssetKind::Dataset, "claim_payments")
        .await
        .unwrap()
        .into_inner();
    let Some(wire::get_object_response::Result::Object(object)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(object.definition_text, released);
    assert_eq!(object.checks_json, None);
}

// scenario: P2-CAT-003
#[tokio::test]
async fn get_generated_model_lists_the_files_and_gives_one_by_name() {
    let scratch = Scratch::released();
    let service = service(&scratch);
    let get = |name: Option<&str>| {
        service.get_generated_model(Request::new(wire::GetGeneratedModelRequest {
            release: release(VERSION),
            name: name.map(str::to_owned),
        }))
    };
    let manifest: Value =
        serde_json::from_str(&scratch.read(&format!("{LINE}/models/v1/manifest.json"))).unwrap();

    // Without a name: every file, with its path, kind and name, and no text.
    let response = get(None).await.unwrap().into_inner();
    let Some(wire::get_generated_model_response::Result::Model(model)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(model.model_digest, manifest["digest"]);
    let listed: Vec<(ModelFileKind, &str, &str)> = model
        .files
        .iter()
        .map(|file| (file.kind(), file.name.as_str(), file.path.as_str()))
        .collect();
    assert_eq!(
        listed,
        [
            (
                ModelFileKind::Cube,
                "claim_payments",
                "property/claims/models/v1/cubes/claim_payments.yml"
            ),
            (
                ModelFileKind::Cube,
                "claim_reserves",
                "property/claims/models/v1/cubes/claim_reserves.yml"
            ),
            (
                ModelFileKind::Cube,
                "claims",
                "property/claims/models/v1/cubes/claims.yml"
            ),
            (
                ModelFileKind::Cube,
                "policies",
                "property/claims/models/v1/cubes/policies.yml"
            ),
            (
                ModelFileKind::Cube,
                "products",
                "property/claims/models/v1/cubes/products.yml"
            ),
            (
                ModelFileKind::View,
                "claims_overview",
                "property/claims/models/v1/views/claims_overview.yml"
            ),
            (
                ModelFileKind::Bindings,
                "bindings.json",
                "property/claims/releases/v1/bindings.json"
            ),
        ]
    );
    assert!(model.files.iter().all(|file| file.text.is_none()));

    // With a name: that one file, with the text the release wrote.
    for (name, key, kind) in [
        (
            "claim_payments",
            "models/v1/cubes/claim_payments.yml",
            ModelFileKind::Cube,
        ),
        (
            "claims_overview",
            "models/v1/views/claims_overview.yml",
            ModelFileKind::View,
        ),
        (
            "bindings.json",
            "releases/v1/bindings.json",
            ModelFileKind::Bindings,
        ),
    ] {
        let response = get(Some(name)).await.unwrap().into_inner();
        let Some(wire::get_generated_model_response::Result::Model(model)) = response.result else {
            panic!("{name}: {response:?}");
        };
        assert_eq!(model.files.len(), 1);
        let file = &model.files[0];
        assert_eq!(file.kind(), kind);
        assert_eq!(file.path, format!("{LINE}/{key}"));
        assert_eq!(
            file.text.as_deref(),
            Some(scratch.read(&format!("{LINE}/{key}")).as_str())
        );
    }

    // A file the release does not have is a refusal, not an error.
    let response = get(Some("no_such")).await.unwrap().into_inner();
    let Some(wire::get_generated_model_response::Result::Refusal(refusal)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(
        (refusal.code(), refusal.at.as_deref()),
        (RefusalCode::UnknownFile, Some("name"))
    );
}

// scenario: P2-CAT-004
#[tokio::test]
async fn get_lineage_answers_with_the_graph_and_the_place_of_an_object() {
    let scratch = Scratch::released();
    let service = service(&scratch);
    let get = |kind: Option<wire::AssetKind>, id: Option<&str>| {
        service.get_lineage(Request::new(wire::GetLineageRequest {
            release: release(VERSION),
            kind: kind.map(Into::into),
            id: id.map(str::to_owned),
        }))
    };

    // The whole graph: every asset and every table its datasets read.
    let response = get(None, None).await.unwrap().into_inner();
    let Some(wire::get_lineage_response::Result::Lineage(lineage)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(lineage.nodes.len(), 38 + 5);
    assert_eq!(lineage.focus, None);
    let table = lineage
        .nodes
        .iter()
        .find(|node| node.kind() == NodeKind::Table && node.id == "dw.ins_claim_payment")
        .unwrap();
    assert_eq!(table.data_source.as_deref(), Some("warehouse"));
    let refers = |from: (AssetKind, &str), to: (AssetKind, &str), how: ReferenceKind| {
        lineage.references.iter().any(|reference| {
            let from_node = reference.from.as_ref().unwrap();
            let to_node = reference.to.as_ref().unwrap();
            from_node.kind() == NodeKind::Asset
                && from_node.asset_kind() == from.0
                && from_node.id == from.1
                && to_node.kind() == NodeKind::Asset
                && to_node.asset_kind() == to.0
                && to_node.id == to.1
                && reference.how() == how
        })
    };
    assert!(refers(
        (AssetKind::Dataset, "claim_payments"),
        (AssetKind::Dimension, "payment_type"),
        ReferenceKind::FieldStandsFor
    ));
    assert!(refers(
        (AssetKind::AnalysisView, "claims_overview"),
        (AssetKind::Dimension, "report_date"),
        ReferenceKind::ViewFieldStandsFor
    ));
    assert!(refers(
        (AssetKind::TechnicalMetric, "tm_paid_per_claim"),
        (AssetKind::TechnicalMetric, "tm_paid_total"),
        ReferenceKind::Input
    ));
    assert!(refers(
        (AssetKind::Baseline, "finance_monthly_2026"),
        (AssetKind::BusinessMetric, "indemnity_severity"),
        ReferenceKind::ValuesOf
    ));
    assert!(refers(
        (AssetKind::Dimension, "region"),
        (AssetKind::Dimension, "country"),
        ReferenceKind::Parent
    ));

    // For a named object: its references, the references to it, and what
    // it rests on and what rests on it, without itself.
    let response = get(Some(AssetKind::Dataset), Some("claim_payments"))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::get_lineage_response::Result::Lineage(lineage)) = response.result else {
        panic!("{response:?}");
    };
    assert_eq!(lineage.nodes.len(), 43);
    let focus = lineage.focus.unwrap();
    assert_eq!(focus.references.len(), 4);
    assert_eq!(focus.referenced_by.len(), 1);
    assert_eq!(
        focus.referenced_by[0].from.as_ref().unwrap().id,
        "claims_overview"
    );
    assert_eq!(focus.depends_on.len(), 13);
    assert_eq!(focus.dependents.len(), 14);
    let itself = |node: &wire::Node| {
        node.kind() == NodeKind::Asset
            && node.asset_kind() == AssetKind::Dataset
            && node.id == "claim_payments"
    };
    assert!(focus.depends_on.iter().all(|node| !itself(node)));
    assert!(focus.dependents.iter().all(|node| !itself(node)));
}

// scenario: P2-CAT-005
#[tokio::test]
async fn list_releases_answers_with_the_versions_of_a_line() {
    let scratch = Scratch::released_with_report();
    // A release that was interrupted before its model manifest was written.
    scratch.release("v3", None);
    scratch.remove(&format!("{LINE}/models/v3/manifest.json"));
    let service = service(&scratch);

    let response = service
        .list_releases(Request::new(wire::ListReleasesRequest {
            business_line: LINE.to_owned(),
        }))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::list_releases_response::Result::Releases(releases)) = response.result else {
        panic!("{response:?}");
    };
    let versions: Vec<&str> = releases
        .releases
        .iter()
        .map(|record| record.version.as_str())
        .collect();
    assert_eq!(versions, ["v1", "v2"]);
    let manifest: Value =
        serde_json::from_str(&scratch.read(&format!("{LINE}/models/v1/manifest.json"))).unwrap();
    let counts: Vec<(AssetKind, u32)> = releases.releases[0]
        .assets
        .iter()
        .map(|count| (count.kind(), count.count))
        .collect();
    assert_eq!(
        counts,
        [
            (AssetKind::Dimension, 7),
            (AssetKind::Dataset, 5),
            (AssetKind::AnalysisView, 1),
            (AssetKind::BusinessMetric, 11),
            (AssetKind::TechnicalMetric, 13),
            (AssetKind::Baseline, 1),
        ]
    );
    for record in &releases.releases {
        assert_eq!(record.model_digest, manifest["digest"]);
    }
    let checks = releases.releases[0].checks.as_ref().unwrap();
    assert_eq!(
        (
            checks.passed,
            checks.failed,
            checks.not_run,
            checks.required
        ),
        (2, 1, 1, false)
    );
    let period: Value = serde_json::from_str(&checks.period_json).unwrap();
    assert_eq!(period["from"], "2026-01-01");
    assert_eq!(period["to"], "2026-03-31");
    assert_eq!(releases.releases[1].checks, None);

    // A line with no release is an empty list.
    let response = service
        .list_releases(Request::new(wire::ListReleasesRequest {
            business_line: "other".to_owned(),
        }))
        .await
        .unwrap()
        .into_inner();
    let Some(wire::list_releases_response::Result::Releases(releases)) = response.result else {
        panic!("{response:?}");
    };
    assert!(releases.releases.is_empty());

    // A name that is not a business line is not a request.
    for line in ["Claims", "../claims", "property/claims/models", ""] {
        let status = service
            .list_releases(Request::new(wire::ListReleasesRequest {
                business_line: line.to_owned(),
            }))
            .await
            .unwrap_err();
        assert_eq!(status.code(), Code::InvalidArgument, "{line:?}");
    }
}

// scenario: P2-CAT-006
#[tokio::test]
async fn a_release_that_is_not_what_its_record_names_is_a_failure_of_the_release() {
    let scratch = Scratch::released();
    let service = service(&scratch);
    let failed = |response: wire::ListObjectsResponse| match response.result {
        Some(wire::list_objects_response::Result::Failure(failure)) => failure,
        other => panic!("{other:?}"),
    };
    let root = scratch.0.to_string_lossy().into_owned();

    // It is not there.
    let response = service
        .list_objects(Request::new(wire::ListObjectsRequest {
            release: release("v9"),
            kind: None,
        }))
        .await
        .unwrap()
        .into_inner();
    let failure = failed(response);
    assert_eq!(failure.kind(), FailureKind::Release);
    assert!(
        failure
            .message
            .contains("`property/claims/v9` has no model manifest"),
        "{}",
        failure.message
    );
    // A name that would leave the repository is a release that is not there.
    let response = service
        .list_objects(Request::new(wire::ListObjectsRequest {
            release: release("../v1"),
            kind: None,
        }))
        .await
        .unwrap()
        .into_inner();
    let failure = failed(response);
    assert_eq!(failure.kind(), FailureKind::Release);
    assert!(
        failure
            .message
            .ends_with("is not a name a release can have"),
        "{}",
        failure.message
    );
    // An asset file was changed after the release: no object of it is listed.
    let key = format!("{LINE}/releases/v1/assets/dimensions/region.yaml");
    let kept = scratch.read(&key);
    scratch.write(&key, &format!("{kept}\n"));
    let response = service
        .list_objects(listed(None))
        .await
        .unwrap()
        .into_inner();
    let failure = failed(response);
    assert_eq!(failure.kind(), FailureKind::Release);
    assert!(
        failure.message.contains("is not the one its record names"),
        "{}",
        failure.message
    );
    // The manifest is missing: the release is not complete.
    let manifest = format!("{LINE}/models/v1/manifest.json");
    let kept_manifest = scratch.read(&manifest);
    scratch.remove(&manifest);
    let response = service
        .list_objects(listed(None))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(failed(response).kind(), FailureKind::Release);
    scratch.write(&manifest, &kept_manifest);
    scratch.write(&key, &kept);

    // No failure carries a path or what a storage wrote.
    for version in ["v9", "../v1"] {
        let response = service
            .list_objects(Request::new(wire::ListObjectsRequest {
                release: release(version),
                kind: None,
            }))
            .await
            .unwrap()
            .into_inner();
        let message = failed(response).message;
        assert!(!message.contains(&root), "{message}");
        assert!(!message.contains("releases/v1"), "{message}");
        assert!(!message.contains("No such file"), "{message}");
    }
}

// scenario: P2-CAT-007
#[tokio::test]
async fn a_refusal_a_failure_and_a_request_that_is_not_one() {
    let scratch = Scratch::released();
    let service = service(&scratch);

    // An object the release does not have: a refusal with its code.
    for (kind, id) in [
        (AssetKind::Dataset, "no_such"),
        (AssetKind::BusinessMetric, "claim_payments"),
    ] {
        let response = service
            .get_object(Request::new(wire::GetObjectRequest {
                release: release(VERSION),
                kind: kind.into(),
                id: id.to_owned(),
            }))
            .await
            .unwrap()
            .into_inner();
        let Some(wire::get_object_response::Result::Refusal(refusal)) = response.result else {
            panic!("{id}: {response:?}");
        };
        assert_eq!(
            (refusal.code(), refusal.at.as_deref()),
            (RefusalCode::UnknownObject, Some("id"))
        );
    }
    let response = service
        .get_lineage(Request::new(wire::GetLineageRequest {
            release: release(VERSION),
            kind: Some(AssetKind::Dimension.into()),
            id: Some("no_such".to_owned()),
        }))
        .await
        .unwrap()
        .into_inner();
    assert!(matches!(
        response.result,
        Some(wire::get_lineage_response::Result::Refusal(refusal))
            if refusal.code() == RefusalCode::UnknownObject
    ));
    // A file the release does not have: a refusal with its code.
    let response = service
        .get_generated_model(Request::new(wire::GetGeneratedModelRequest {
            release: release(VERSION),
            name: Some("no_such".to_owned()),
        }))
        .await
        .unwrap()
        .into_inner();
    assert!(matches!(
        response.result,
        Some(wire::get_generated_model_response::Result::Refusal(refusal))
            if refusal.code() == RefusalCode::UnknownFile
    ));
    // A release that is not there: a failure of the kind of the release.
    // Neither is a gRPC error.
    let response = service
        .get_object(Request::new(wire::GetObjectRequest {
            release: release("v9"),
            kind: AssetKind::Dataset.into(),
            id: "claim_payments".to_owned(),
        }))
        .await
        .unwrap()
        .into_inner();
    assert!(matches!(
        response.result,
        Some(wire::get_object_response::Result::Failure(failure))
            if failure.kind() == FailureKind::Release
    ));

    // What is not a request.
    let invalid = |status: tonic::Status, what: &str| {
        assert_eq!(status.code(), Code::InvalidArgument, "{what}");
    };
    // No release.
    invalid(
        service
            .list_objects(Request::new(wire::ListObjectsRequest {
                release: None,
                kind: None,
            }))
            .await
            .unwrap_err(),
        "ListObjects",
    );
    invalid(
        service
            .get_object(Request::new(wire::GetObjectRequest {
                release: None,
                kind: AssetKind::Dataset.into(),
                id: "claim_payments".to_owned(),
            }))
            .await
            .unwrap_err(),
        "GetObject",
    );
    invalid(
        service
            .get_generated_model(Request::new(wire::GetGeneratedModelRequest {
                release: None,
                name: None,
            }))
            .await
            .unwrap_err(),
        "GetGeneratedModel",
    );
    invalid(
        service
            .get_lineage(Request::new(wire::GetLineageRequest {
                release: None,
                kind: None,
                id: None,
            }))
            .await
            .unwrap_err(),
        "GetLineage",
    );
    // A kind that is not one of the six: unset, or a number no kind has.
    for kind in [0, 7, -1] {
        invalid(
            service
                .get_object(Request::new(wire::GetObjectRequest {
                    release: release(VERSION),
                    kind,
                    id: "claim_payments".to_owned(),
                }))
                .await
                .unwrap_err(),
            "GetObject kind",
        );
        invalid(
            service
                .list_objects(Request::new(wire::ListObjectsRequest {
                    release: release(VERSION),
                    kind: Some(kind),
                }))
                .await
                .unwrap_err(),
            "ListObjects kind",
        );
    }
    // A kind and no id, an id and no kind.
    invalid(
        service
            .get_object(Request::new(wire::GetObjectRequest {
                release: release(VERSION),
                kind: AssetKind::Dataset.into(),
                id: String::new(),
            }))
            .await
            .unwrap_err(),
        "GetObject id",
    );
    invalid(
        service
            .get_lineage(Request::new(wire::GetLineageRequest {
                release: release(VERSION),
                kind: Some(AssetKind::Dataset.into()),
                id: None,
            }))
            .await
            .unwrap_err(),
        "GetLineage kind",
    );
    invalid(
        service
            .get_lineage(Request::new(wire::GetLineageRequest {
                release: release(VERSION),
                kind: None,
                id: Some("claim_payments".to_owned()),
            }))
            .await
            .unwrap_err(),
        "GetLineage id",
    );
}

// scenario: P2-CAT-008
#[tokio::test]
async fn a_token_is_asked_where_one_is_set_and_an_admitted_call_is_logged_and_counted() {
    let scratch = Scratch::released();
    let token = "a-token-of-sixteen-or-more";
    assert!(Access::new(Some("short")).is_err());
    assert!(Access::new(Some("with a space in it, long")).is_err());

    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let logged = Arc::clone(&lines);
    let guarded = service(&scratch)
        .with_access(Access::new(Some(token)).unwrap())
        .with_log(move |line| logged.lock().unwrap().push(line));
    let telemetry = guarded.telemetry();

    // Before any call: nothing open, nothing counted.
    let before = telemetry.render();
    assert!(
        before.contains("ppcube_catalogue_releases_open 0\n"),
        "{before}"
    );
    assert!(
        !before.contains("ppcube_catalogue_requests_total{"),
        "{before}"
    );
    assert!(
        before.contains(concat!(
            "ppcube_catalogue_build_info{version=\"",
            env!("CARGO_PKG_VERSION"),
            "\"} 1\n"
        )),
        "{before}"
    );

    // Every call needs the token; none of them says which part was wrong.
    for header in [
        None,
        Some("Bearer wrong-token-of-enough-length"),
        Some("bearer a-token-of-sixteen-or-more"),
    ] {
        let mut request = listed(None);
        if let Some(header) = header {
            request
                .metadata_mut()
                .insert("authorization", header.parse().unwrap());
        }
        let status = guarded.list_objects(request).await.unwrap_err();
        assert_eq!(status.code(), Code::Unauthenticated, "{header:?}");
        assert_eq!(status.message(), "a valid bearer token is required");
    }
    let with_token = |request: &mut Request<wire::ListObjectsRequest>| {
        request
            .metadata_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
    };
    let mut request = listed(None);
    with_token(&mut request);
    guarded.list_objects(request).await.unwrap();
    // One that ends refused is admitted, and logged as it ended.
    let mut request = Request::new(wire::GetObjectRequest {
        release: release(VERSION),
        kind: AssetKind::Dataset.into(),
        id: "no_such".to_owned(),
    });
    request
        .metadata_mut()
        .insert("authorization", format!("Bearer {token}").parse().unwrap());
    let response = guarded.get_object(request).await.unwrap().into_inner();
    assert!(matches!(
        response.result,
        Some(wire::get_object_response::Result::Refusal(_))
    ));

    // The scrapes count each call by the call and how it ended.
    let after = telemetry.render();
    for line in [
        "ppcube_catalogue_requests_total{rpc=\"ListObjects\",outcome=\"unauthenticated\"} 3\n",
        "ppcube_catalogue_requests_total{rpc=\"ListObjects\",outcome=\"ok\"} 1\n",
        "ppcube_catalogue_requests_total{rpc=\"GetObject\",outcome=\"refused\"} 1\n",
        "ppcube_catalogue_releases_open 1\n",
    ] {
        assert!(after.contains(line), "{line}: {after}");
    }
    // Nothing a caller wrote is a label or a value: no release, no object,
    // no token.
    for written in [LINE, "no_such", token] {
        assert!(!after.contains(written), "{written}: {after}");
    }

    // One line an admitted request: the call, the release, the outcome. Not
    // a definition, and not what a caller wrote that is no name.
    let lines: Vec<Value> = lines
        .lock()
        .unwrap()
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let told: Vec<(&str, &str, &str)> = lines
        .iter()
        .map(|line| {
            (
                line["rpc"].as_str().unwrap(),
                line["outcome"].as_str().unwrap(),
                line["business_line"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [("ListObjects", "ok", LINE), ("GetObject", "refused", LINE)]
    );
    assert!(lines.iter().all(|line| line["version"] == VERSION));
    for written in ["claim_payments", "Everything paid on claims", "no_such"] {
        assert!(
            lines.iter().all(|line| !line.to_string().contains(written)),
            "{written}: {lines:?}"
        );
    }
}

// scenario: P2-CAT-009
#[test]
fn releases_are_opened_once_and_kept_up_to_a_number() {
    let scratch = Scratch::released();
    scratch.release("v2", None);
    scratch.release("v3", None);
    let releases = Releases::new(scratch.repository(), 2);
    assert!(releases.is_empty());

    let first = releases.get(LINE, VERSION).unwrap();
    // Opened once: the same value again, also after its files are gone.
    scratch.remove(&format!("{LINE}/models/v1/manifest.json"));
    assert!(Arc::ptr_eq(&first, &releases.get(LINE, VERSION).unwrap()));
    releases.get(LINE, "v2").unwrap();
    assert_eq!(releases.len(), 2);
    // A third makes the one opened first go; asked for again, it is read
    // again, and is not there any more.
    releases.get(LINE, "v3").unwrap();
    assert_eq!(releases.len(), 2);
    assert!(releases.get(LINE, VERSION).is_err());
    // What cannot be opened is not kept, and is found once it is complete.
    assert_eq!(releases.len(), 2);
    assert!(releases.get(LINE, "v4").is_err());
    scratch.release("v4", None);
    releases.get(LINE, "v4").unwrap();
}
