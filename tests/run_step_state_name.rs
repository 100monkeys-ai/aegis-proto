//! A workflow step's own state, named on the two RPCs through which a
//! workflow's gated Actions run (AEGIS ADR-164, Update of 2026-12-16, item
//! 3): the gate decides a step's call from that state's `approval` in the
//! run's registered manifest version, never from a person's standing allow.
//! The field is optional: a request without it still decodes, and the gate
//! decides such a call `ask`.

use aegis_orchestrator_proto::aegis::runtime::v1::{
    RunHostActionRequest, RunRepositoryActionRequest,
};
use prost::Message;

#[test]
fn a_repository_step_names_its_state() {
    let sent = RunRepositoryActionRequest {
        workflow_execution_id: "0b6f4c1e-8d2a-4f5b-9c3d-7e1a2b3c4d5e".to_string(),
        action: "tree_land".to_string(),
        message: Some("land the change".to_string()),
        state_name: Some("LAND".to_string()),
    };
    let received =
        RunRepositoryActionRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received.state_name.as_deref(), Some("LAND"));
    assert_eq!(received, sent);
}

#[test]
fn a_host_step_names_its_state() {
    let sent = RunHostActionRequest {
        workflow_execution_id: "0b6f4c1e-8d2a-4f5b-9c3d-7e1a2b3c4d5e".to_string(),
        action: "host_state_apply".to_string(),
        args_json: r#"{"name":"web"}"#.to_string(),
        state_name: Some("APPLY".to_string()),
    };
    let received = RunHostActionRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received.state_name.as_deref(), Some("APPLY"));
    assert_eq!(received, sent);
}

#[test]
fn a_step_that_names_no_state_still_decodes_with_none() {
    let sent = RunHostActionRequest {
        workflow_execution_id: "run-1".to_string(),
        action: "host_state_apply".to_string(),
        args_json: "{}".to_string(),
        ..Default::default()
    };
    let received = RunHostActionRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received.state_name, None);
}
