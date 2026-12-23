//! A volume file's mode through the FUSE daemon and across nodes (AEGIS
//! ADR-036 Update `file-modes-2026-12-22`, M5): a create carries the mode it
//! asks for (`FsalCreateFileRequest.mode`), and a `chmod` is `SetMode` on
//! `FsalService` and on `RemoteStorageService`.

use aegis_orchestrator_proto::aegis::runtime::v1::fsal_service_server::FsalService;
use aegis_orchestrator_proto::aegis::runtime::v1::{
    FsalAccessPolicy, FsalCreateFileRequest, FsalSetModeRequest,
};
use aegis_orchestrator_proto::aegis::storage::v1::{
    remote_storage_service_server::RemoteStorageService, SetModeRequest,
};
use prost::Message;

/// The FUSE daemon's service declares the RPC: this does not compile
/// without it.
#[allow(dead_code)]
fn the_fsal_service_declares_set_mode<T: FsalService>() {
    let _ = T::set_mode;
}

/// The remote storage service declares the RPC: this does not compile
/// without it.
#[allow(dead_code)]
fn the_remote_storage_service_declares_set_mode<T: RemoteStorageService>() {
    let _ = T::set_mode;
}

fn policy() -> Option<FsalAccessPolicy> {
    Some(FsalAccessPolicy {
        read_paths: vec!["/workspace/**".to_string()],
        write_paths: vec!["/workspace/**".to_string()],
    })
}

#[test]
fn a_create_carries_the_mode_it_asks_for() {
    let sent = FsalCreateFileRequest {
        execution_id: "8c4e7f3a-1d2b-4c5e-9f6a-7b8c9d0e1f2a".to_string(),
        volume_id: "1b2c3d4e-5f60-4718-8293-a4b5c6d7e8f9".to_string(),
        path: "/workspace/run.sh".to_string(),
        policy: policy(),
        workflow_execution_id: String::new(),
        mode: 0o755,
        request_id: "5f0c2a7e-8d41-4b9a-a3e6-0c7d9b1f2e34".to_string(),
    };
    let received = FsalCreateFileRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}

#[test]
fn a_set_mode_request_round_trips_every_field() {
    let sent = FsalSetModeRequest {
        execution_id: String::new(),
        volume_id: "1b2c3d4e-5f60-4718-8293-a4b5c6d7e8f9".to_string(),
        path: "/workspace/run.sh".to_string(),
        policy: policy(),
        mode: 0o644,
        workflow_execution_id: "2c3d4e5f-6071-4829-93a4-b5c6d7e8f901".to_string(),
        request_id: "5f0c2a7e-8d41-4b9a-a3e6-0c7d9b1f2e34".to_string(),
    };
    let received = FsalSetModeRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}

#[test]
fn a_remote_set_mode_request_round_trips_every_field() {
    let sent = SetModeRequest {
        envelope: None,
        volume_id: "1b2c3d4e-5f60-4718-8293-a4b5c6d7e8f9".to_string(),
        path: "/run.sh".to_string(),
        mode: 0o755,
    };
    let received = SetModeRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}
