//! `CreateWorkspaceVolumeRequest.initial_files` (ADR-087 D6, DEC-87 clause 6;
//! aegis-architecture ITEM-104): the files the orchestrator writes into a new
//! workspace volume before it answers, so `params.json` is in the workspace
//! before `WRITE_CODE` runs. Keyed by path relative to the volume root.

use aegis_orchestrator_proto::aegis::runtime::v1::CreateWorkspaceVolumeRequest;
use prost::Message;
use std::collections::HashMap;

#[test]
fn a_workspace_volume_request_carries_its_initial_files() {
    let sent = CreateWorkspaceVolumeRequest {
        workflow_execution_id: "2c3d4e5f-6071-4829-93a4-b5c6d7e8f901".to_string(),
        tenant_id: "zaru-consumer".to_string(),
        ttl_hours: 1,
        size_limit_mb: 0,
        initial_files: HashMap::from([(
            "params.json".to_string(),
            br#"{"city":"Lisbon"}"#.to_vec(),
        )]),
    };
    let received = CreateWorkspaceVolumeRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
    assert_eq!(
        received.initial_files.get("params.json").map(Vec::as_slice),
        Some(br#"{"city":"Lisbon"}"#.as_slice())
    );
}

#[test]
fn a_request_without_initial_files_still_decodes_as_an_empty_map() {
    let sent = CreateWorkspaceVolumeRequest {
        workflow_execution_id: "2c3d4e5f-6071-4829-93a4-b5c6d7e8f901".to_string(),
        tenant_id: "zaru-consumer".to_string(),
        ttl_hours: 1,
        size_limit_mb: 0,
        initial_files: HashMap::new(),
    };
    let received = CreateWorkspaceVolumeRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert!(received.initial_files.is_empty());
}
