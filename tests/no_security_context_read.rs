//! AEGIS ADR-168: the gateway serves no read of security contexts. Contexts
//! have one store, core's, and nothing consumes a gateway read, so
//! `ListSecurityContexts` and `GetSecurityContext` (added in #40) are not part
//! of the contract, nor are their messages.

const SEAL_GATEWAY_PROTO: &str = include_str!("../proto/seal_gateway.proto");

#[test]
fn the_gateway_contract_has_no_security_context_read() {
    for gone in [
        "rpc ListSecurityContexts",
        "rpc GetSecurityContext",
        "message ListSecurityContextsRequest",
        "message ListSecurityContextsResponse",
        "message GetSecurityContextRequest",
        "message GetSecurityContextResponse",
        "message SecurityContextView",
        "message CapabilityView",
        "message CliToolEgressView",
    ] {
        assert!(
            !SEAL_GATEWAY_PROTO.contains(gone),
            "seal_gateway.proto still declares `{gone}` (ADR-168 removes it)"
        );
    }
}
