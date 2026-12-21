//! `RunImageBuild` (AEGIS ADR-174): a workflow's `image.build` state, run by
//! the orchestrator on its node's rootless engine, answered with an outcome
//! and, when built, the image by content address or by registry digest.

use std::collections::HashMap;

use aegis_orchestrator_proto::aegis::runtime::v1::aegis_runtime_server::AegisRuntime;
use aegis_orchestrator_proto::aegis::runtime::v1::{
    egress_rule, EgressRule, ImageBuildOutcome, ImageBuildSource, NetworkPolicy,
    RunImageBuildRequest, RunImageBuildResponse,
};
use prost::Message;

/// The request with only the fields every build sets: no target, no
/// platforms, no build args, no network, no timeout.
#[derive(Clone, PartialEq, prost::Message)]
struct RequestWithoutOptionals {
    #[prost(string, tag = "1")]
    workflow_execution_id: String,
    #[prost(string, tag = "2")]
    state_name: String,
    #[prost(string, tag = "3")]
    name: String,
    #[prost(message, optional, tag = "4")]
    source: Option<ImageBuildSource>,
    #[prost(string, tag = "5")]
    context: String,
    #[prost(string, tag = "6")]
    file: String,
    #[prost(string, tag = "10")]
    destination: String,
}

/// The response with no field set.
#[derive(Clone, PartialEq, prost::Message)]
struct EmptyResponse {}

/// The service declares the RPC: this does not compile without it.
#[allow(dead_code)]
fn the_service_declares_run_image_build<T: AegisRuntime>() {
    let _ = T::run_image_build;
}

fn the_source() -> ImageBuildSource {
    ImageBuildSource {
        tree: "repos/nuclear-notes".to_string(),
        revision: "8139".to_string(),
    }
}

#[test]
fn a_request_round_trips_every_field() {
    let sent = RunImageBuildRequest {
        workflow_execution_id: "0b6f4c1e-8d2a-4f5b-9c3d-7e1a2b3c4d5e".to_string(),
        state_name: "APP_IMAGE".to_string(),
        name: "Image — app".to_string(),
        source: Some(the_source()),
        context: ".".to_string(),
        file: "apps/web/Dockerfile".to_string(),
        target: Some("app".to_string()),
        platforms: vec!["linux/amd64".to_string(), "linux/arm64".to_string()],
        build_args: HashMap::from([("IMAGE_SHA".to_string(), "8139".to_string())]),
        destination: "nuclear-notes/app".to_string(),
        network: Some(NetworkPolicy {
            egress: vec![EgressRule {
                target: Some(egress_rule::Target::Preset("npm".to_string())),
                ..Default::default()
            }],
            peers: Vec::new(),
        }),
        timeout: "900s".to_string(),
    };

    let received = RunImageBuildRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");

    assert_eq!(received.state_name, "APP_IMAGE");
    assert_eq!(received.name, "Image — app");
    let source = received.source.clone().expect("source decoded absent");
    assert_eq!(source.tree, "repos/nuclear-notes");
    assert_eq!(source.revision, "8139");
    assert_eq!(received.context, ".");
    assert_eq!(received.file, "apps/web/Dockerfile");
    assert_eq!(received.target.as_deref(), Some("app"));
    assert_eq!(received.platforms, ["linux/amd64", "linux/arm64"]);
    assert_eq!(
        received.build_args.get("IMAGE_SHA").map(String::as_str),
        Some("8139")
    );
    assert_eq!(received.destination, "nuclear-notes/app");
    assert_eq!(received.network.as_ref().map(|n| n.egress.len()), Some(1));
    assert_eq!(received.timeout, "900s");
    assert_eq!(received, sent);
}

#[test]
fn a_request_with_only_the_required_fields_decodes_with_no_network_and_no_target() {
    let bytes = RequestWithoutOptionals {
        workflow_execution_id: "run-1".to_string(),
        state_name: "PG_IMAGE".to_string(),
        name: "Image — postgres".to_string(),
        source: Some(the_source()),
        context: "db".to_string(),
        file: "db/Dockerfile".to_string(),
        destination: "nuclear-notes/postgres".to_string(),
    }
    .encode_to_vec();

    let received = RunImageBuildRequest::decode(bytes.as_slice()).expect("decodes");

    assert_eq!(received.state_name, "PG_IMAGE");
    assert_eq!(received.target, None, "target decoded present");
    assert!(received.platforms.is_empty());
    assert!(received.build_args.is_empty());
    assert_eq!(
        received.network, None,
        "no network block must decode as no network, never as an empty policy"
    );
    assert_eq!(received.timeout, "");
}

#[test]
fn the_outcomes_hold_their_wire_numbers() {
    assert_eq!(ImageBuildOutcome::Unspecified as i32, 0);
    assert_eq!(ImageBuildOutcome::Built as i32, 1);
    assert_eq!(ImageBuildOutcome::Refused as i32, 2);
    assert_eq!(ImageBuildOutcome::Failed as i32, 3);
    assert_eq!(ImageBuildOutcome::TimedOut as i32, 4);
    assert_eq!(
        ImageBuildOutcome::TimedOut.as_str_name(),
        "IMAGE_BUILD_OUTCOME_TIMED_OUT"
    );
}

#[test]
fn a_pushed_build_round_trips_its_reference_and_digest() {
    let digest = format!("sha256:{}", "a".repeat(64));
    let sent = RunImageBuildResponse {
        outcome: ImageBuildOutcome::Built as i32,
        image: Some(format!("registry.example/nuclear-notes/app@{digest}")),
        image_id: Some(format!("sha256:{}", "b".repeat(64))),
        registry: Some("registry.example".to_string()),
        digest: Some(digest.clone()),
        node_id: "node-1".to_string(),
        duration_ms: 3_600_000 * 2,
        log: "STEP 1/9: FROM …".to_string(),
        sentence: None,
    };

    let received = RunImageBuildResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");

    assert_eq!(received.outcome(), ImageBuildOutcome::Built);
    assert_eq!(received.digest.as_deref(), Some(digest.as_str()));
    assert_eq!(received.registry.as_deref(), Some("registry.example"));
    assert_eq!(received.node_id, "node-1");
    assert_eq!(received.duration_ms, 7_200_000u64);
    assert_eq!(received, sent);
}

#[test]
fn an_unpushed_build_names_its_image_by_content_address_alone() {
    let id = format!("sha256:{}", "c".repeat(64));
    let sent = RunImageBuildResponse {
        outcome: ImageBuildOutcome::Built as i32,
        image: Some(id.clone()),
        image_id: Some(id.clone()),
        node_id: "node-2".to_string(),
        ..Default::default()
    };

    let received = RunImageBuildResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");

    assert_eq!(received.image.as_deref(), Some(id.as_str()));
    assert_eq!(received.registry, None, "registry decoded present");
    assert_eq!(received.digest, None, "digest decoded present");
}

#[test]
fn a_refusal_carries_its_sentence_and_no_image() {
    let sent = RunImageBuildResponse {
        outcome: ImageBuildOutcome::Refused as i32,
        node_id: "node-1".to_string(),
        sentence: Some("node node-1 is not a build host".to_string()),
        ..Default::default()
    };

    let received = RunImageBuildResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");

    assert_eq!(received.outcome(), ImageBuildOutcome::Refused);
    assert_eq!(received.image, None);
    assert_eq!(
        received.sentence.as_deref(),
        Some("node node-1 is not a build host")
    );
}

#[test]
fn an_empty_response_decodes_as_an_unspecified_outcome() {
    let received = RunImageBuildResponse::decode(EmptyResponse {}.encode_to_vec().as_slice())
        .expect("decodes");

    assert_eq!(received.outcome(), ImageBuildOutcome::Unspecified);
    assert_eq!(received.image, None);
    assert_eq!(received.sentence, None);
}
