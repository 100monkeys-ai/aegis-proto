//! `CortexService.RemoveTenant`: one call removes what Cortex holds for one
//! tenant, and answers how many entries of each kind went.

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
        patterns: 1,
        trajectories: 2,
        agents: 3,
        workflows: 4,
    };
    let received = RemoveTenantResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received, sent);
}
