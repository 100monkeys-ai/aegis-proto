//! `FsalService.Sync` (AEGIS ADR-036 Updates, storage step 4): fsync of a
//! volume whose new files the serving host queues.

use aegis_orchestrator_proto::aegis::runtime::v1::fsal_service_server::FsalService;
use aegis_orchestrator_proto::aegis::runtime::v1::FsalSyncRequest;
use prost::Message;

/// The service declares the RPC: this does not compile without it.
#[allow(dead_code)]
fn the_service_declares_sync<T: FsalService>() {
    let _ = T::sync;
}

#[test]
fn a_sync_request_round_trips_every_field() {
    let sent = FsalSyncRequest {
        execution_id: "8c4e7f3a-1d2b-4c5e-9f6a-7b8c9d0e1f2a".to_string(),
        volume_id: "1b2c3d4e-5f60-4718-8293-a4b5c6d7e8f9".to_string(),
        workflow_execution_id: "2c3d4e5f-6071-4829-93a4-b5c6d7e8f901".to_string(),
        request_id: "5f0c2a7e-8d41-4b9a-a3e6-0c7d9b1f2e34".to_string(),
    };
    let received = FsalSyncRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}
