//! Every FsalService request carries `request_id` (zaru ITEM-1462): the FUSE
//! daemon sets a fresh one per call, inside the SEAL-signed payload, so two
//! identical FUSE calls within one second have different replay keys
//! (ADR-167 D2 check 4: the token's `jti` plus the digest of the signed
//! message). Without it the second of two identical Getattr calls is refused
//! as a replay.

use aegis_orchestrator_proto::aegis::runtime::v1::{
    FsalCreateFileRequest, FsalGetattrRequest, FsalLookupRequest, FsalMutateRequest,
    FsalReadRequest, FsalReaddirRequest, FsalRenameRequest, FsalSetModeRequest, FsalSyncRequest,
    FsalTruncateRequest, FsalWriteRequest,
};
use prost::Message;

const ID: &str = "5f0c2a7e-8d41-4b9a-a3e6-0c7d9b1f2e34";

fn round_trips<M: Message + Default + PartialEq + std::fmt::Debug>(sent: M) {
    let received = M::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}

#[test]
fn every_fsal_request_carries_a_request_id() {
    round_trips(FsalGetattrRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalLookupRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalReaddirRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalReadRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalWriteRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalCreateFileRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalMutateRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalSyncRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalRenameRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalTruncateRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
    round_trips(FsalSetModeRequest {
        request_id: ID.to_string(),
        ..Default::default()
    });
}

#[test]
fn two_otherwise_identical_getattr_calls_encode_differently() {
    let call = |request_id: &str| FsalGetattrRequest {
        execution_id: "8c4e7f3a-1d2b-4c5e-9f6a-7b8c9d0e1f2a".to_string(),
        volume_id: "1b2c3d4e-5f60-4718-8293-a4b5c6d7e8f9".to_string(),
        path: "/workspace/main.py".to_string(),
        request_id: request_id.to_string(),
        ..Default::default()
    };
    let first = call("5f0c2a7e-8d41-4b9a-a3e6-0c7d9b1f2e34");
    let second = call("9a1b3c5d-7e9f-4a1b-8c3d-5e7f9a1b3c5d");
    assert_ne!(first.encode_to_vec(), second.encode_to_vec());
}
