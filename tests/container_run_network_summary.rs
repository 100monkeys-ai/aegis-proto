//! A ContainerRun step's response carries what the network layer carried
//! and refused for its container (AEGIS ADR-169 D11): the count of the
//! connections carried, what was refused, each once, and the count of the
//! refusals past those named. A step whose node says nothing of it decodes
//! with none.

use aegis_orchestrator_proto::aegis::runtime::v1::{
    ExecuteContainerRunResponse, StepNetworkSummary,
};
use prost::Message;

#[test]
fn a_container_run_response_carries_what_the_network_layer_carried_and_refused() {
    let sent = ExecuteContainerRunResponse {
        exit_code: 6,
        stderr: "curl: (6) Could not resolve host: example.org\n".to_string(),
        network: Some(StepNetworkSummary {
            allowed: 3,
            denied: vec!["example.org".to_string(), "example.net:443".to_string()],
            denied_further: 2,
        }),
        ..Default::default()
    };
    let received =
        ExecuteContainerRunResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    let network = received
        .network
        .clone()
        .expect("the response has its network");
    assert_eq!(network.allowed, 3);
    assert_eq!(network.denied, ["example.org", "example.net:443"]);
    assert_eq!(network.denied_further, 2);
    assert_eq!(received, sent);
}

#[test]
fn a_response_that_says_nothing_of_the_network_decodes_with_none() {
    let sent = ExecuteContainerRunResponse {
        exit_code: 0,
        ..Default::default()
    };
    let received =
        ExecuteContainerRunResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received.network, None);
}

#[test]
fn the_network_is_field_9_of_the_response() {
    // Field 9, length-delimited, holding field 1 (varint) = 5.
    let wire = [(9 << 3 | 2) as u8, 2, (1 << 3) as u8, 5];
    let received = ExecuteContainerRunResponse::decode(wire.as_slice()).expect("decodes");
    assert_eq!(
        received.network,
        Some(StepNetworkSummary {
            allowed: 5,
            ..Default::default()
        })
    );
}
