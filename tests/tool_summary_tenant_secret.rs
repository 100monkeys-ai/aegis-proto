//! `ToolSummary.tenant_secret` (AEGIS ADR-167 D11.2): a CLI tool whose
//! registration names a `TenantSecret` says which secret, by vault path and
//! field, so core can read it and seal it to the gateway for each call. The
//! environment variable the gateway sets is not part of it.

use aegis_orchestrator_proto::aegis::seal_gateway::v1::{TenantSecretRef, ToolSummary};
use prost::Message;

#[test]
fn a_tool_summary_names_its_tenant_secret_by_path_and_field() {
    let sent = ToolSummary {
        name: "wrangler-pages-deploy".to_string(),
        kind: "cli".to_string(),
        tenant_secret: Some(TenantSecretRef {
            path: "cloudflare/pages".to_string(),
            field: "api_token".to_string(),
        }),
        ..Default::default()
    };
    let received = ToolSummary::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}

#[test]
fn a_tool_with_no_tenant_secret_names_none() {
    let sent = ToolSummary {
        name: "jq".to_string(),
        kind: "cli".to_string(),
        ..Default::default()
    };
    let received = ToolSummary::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received.tenant_secret, None);
}
