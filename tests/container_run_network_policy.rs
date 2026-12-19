//! A ContainerRun step carries its state's network policy as a typed
//! message (AEGIS ADR-169 D1, and its Update of 2026-12-19 item 2): egress
//! rules by host, preset or `any_public_host`, with ports, protocol and TLS
//! mode, and peer rules naming the state's services. `network_mode` (field
//! 16) is gone and its number reserved, so a sender still writing it is not
//! read as a policy.

use aegis_orchestrator_proto::aegis::runtime::v1::{
    egress_rule::Target, EgressRule, ExecuteContainerRunRequest, NetworkPolicy, NetworkProtocol,
    PeerRule, SecretInjection, TlsMode,
};
use prost::Message;

fn ci_policy() -> NetworkPolicy {
    NetworkPolicy {
        egress: vec![
            EgressRule {
                target: Some(Target::Host("carbonforge.dev".to_string())),
                ports: vec![443],
                protocol: NetworkProtocol::Tls as i32,
                ..Default::default()
            },
            EgressRule {
                target: Some(Target::Preset("crates".to_string())),
                ..Default::default()
            },
            EgressRule {
                target: Some(Target::AnyPublicHost(true)),
                ports: vec![443],
                ..Default::default()
            },
            EgressRule {
                target: Some(Target::Host("api.example.com".to_string())),
                ports: vec![443],
                protocol: NetworkProtocol::Http as i32,
                tls: TlsMode::Terminate as i32,
                paths: vec!["POST /v1/deploy".to_string()],
                inject: Some(SecretInjection {
                    header: "Authorization".to_string(),
                    secret: "((secret.deploy/api#token))".to_string(),
                }),
            },
        ],
        peers: vec![PeerRule {
            service: "postgres".to_string(),
            ports: vec![5432],
        }],
    }
}

#[test]
fn a_container_run_step_carries_its_states_network_policy() {
    let sent = ExecuteContainerRunRequest {
        execution_id: "0b6f4c1e-8d2a-4f5b-9c3d-7e1a2b3c4d5e".to_string(),
        state_name: "BUILD".to_string(),
        network: Some(ci_policy()),
        ..Default::default()
    };
    let received =
        ExecuteContainerRunRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received.network, Some(ci_policy()));
    assert_eq!(received, sent);
}

#[test]
fn a_step_with_no_policy_decodes_with_none() {
    let sent = ExecuteContainerRunRequest {
        execution_id: "run-1".to_string(),
        ..Default::default()
    };
    let received =
        ExecuteContainerRunRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received.network, None);
}

#[test]
fn a_sender_still_writing_network_mode_is_not_read_as_a_policy() {
    // Field 16, length-delimited: `network_mode: "egress"` as it was sent.
    let mut wire = vec![(16 << 3 | 2) as u8, 0x01, 6];
    wire.extend_from_slice(b"egress");
    let received = ExecuteContainerRunRequest::decode(wire.as_slice()).expect("decodes");
    assert_eq!(received.network, None);
    assert_eq!(received, ExecuteContainerRunRequest::default());
}
