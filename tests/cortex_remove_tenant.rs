//! `CortexService.RemoveTenant`: one call removes one tenant's trajectories and
//! discovery entries, and answers how many of each kind went. Learned patterns
//! stay, so the answer has no count of them.

use aegis_orchestrator_proto::aegis::cortex::v1::{RemoveTenantRequest, RemoveTenantResponse};
use prost::Message;

#[test]
fn the_request_names_its_tenant() {
    let sent = RemoveTenantRequest {
        tenant_id: "tenant-a".to_string(),
    };
    let received = RemoveTenantRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received, sent);
}

#[test]
fn the_answer_counts_each_kind_apart() {
    let sent = RemoveTenantResponse {
        trajectories: 1,
        agents: 2,
        workflows: 3,
    };
    let received = RemoveTenantResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received, sent);
}
