//! `server_url` and `credential_headers` (AEGIS ADR-137 R4, ADR-158 R15): the
//! orchestrator hands the gateway the person's server URL and the headers it
//! substituted from the binding's template, for this call only. A message
//! encoded before the fields existed decodes with both empty. The OpenBao
//! document is not a field.

use aegis_orchestrator_proto::aegis::seal_gateway::v1::{
    BoundServer, Header, InvokeToolRequest, ResolvedCredential,
};
use prost::Message;

/// `InvokeToolRequest` as it stood before fields 8 and 9: a registered server,
/// addressed by name, with a bearer credential and no URL.
#[derive(Clone, PartialEq, prost::Message)]
struct InvokeToolRequestBeforeOwnServer {
    #[prost(string, tag = "1")]
    execution_id: String,
    #[prost(string, tag = "2")]
    tenant_id: String,
    #[prost(string, tag = "4")]
    server: String,
    #[prost(string, tag = "5")]
    tool: String,
    #[prost(string, tag = "6")]
    arguments_json: String,
    #[prost(message, optional, tag = "7")]
    credential: Option<ResolvedCredential>,
}

/// `BoundServer` as it stood before fields 3 and 4.
#[derive(Clone, PartialEq, prost::Message)]
struct BoundServerBeforeOwnServer {
    #[prost(string, tag = "1")]
    server: String,
    #[prost(message, optional, tag = "2")]
    credential: Option<ResolvedCredential>,
}

/// The two new fields at the numbers ADR-137 and ADR-158 reserved. Decoding a
/// full message into this witness fails if those numbers move.
#[derive(Clone, PartialEq, prost::Message)]
struct OwnServerOnInvoke {
    #[prost(string, tag = "8")]
    server_url: String,
    #[prost(message, repeated, tag = "9")]
    credential_headers: Vec<Header>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct OwnServerOnBound {
    #[prost(string, tag = "3")]
    server_url: String,
    #[prost(message, repeated, tag = "4")]
    credential_headers: Vec<Header>,
}

fn bearer() -> ResolvedCredential {
    ResolvedCredential {
        kind: 1,
        value: "token-from-the-binding".to_string(),
    }
}

fn substituted() -> Vec<Header> {
    vec![
        Header {
            name: "Authorization".to_string(),
            value: "Bearer substituted-access".to_string(),
        },
        Header {
            name: "X-Api-Key".to_string(),
            value: "substituted-key".to_string(),
        },
    ]
}

#[test]
fn invoke_tool_request_round_trips_the_url_and_the_substituted_headers() {
    let sent = InvokeToolRequest {
        execution_id: "exec-1".to_string(),
        tenant_id: "acme".to_string(),
        acting: None,
        server: "notes".to_string(),
        tool: "search".to_string(),
        arguments_json: r#"{"q":"ledger"}"#.to_string(),
        credential: None,
        server_url: "https://mcp.example.com/mcp".to_string(),
        credential_headers: substituted(),
        policy: None,
    };

    let bytes = sent.encode_to_vec();
    let received = InvokeToolRequest::decode(bytes.as_slice()).expect("decodes");
    assert_eq!(received, sent);

    let witness = OwnServerOnInvoke::decode(bytes.as_slice()).expect("field numbers");
    assert_eq!(witness.server_url, "https://mcp.example.com/mcp");
    assert_eq!(witness.credential_headers, substituted());
    assert!(
        !String::from_utf8_lossy(&bytes).contains("token-from-the-binding"),
        "the raw token rode along on a call that carried substituted headers"
    );
}

#[test]
fn an_invoke_encoded_before_the_fields_existed_decodes_with_them_empty() {
    let old = InvokeToolRequestBeforeOwnServer {
        execution_id: "exec-1".to_string(),
        tenant_id: "acme".to_string(),
        server: "github".to_string(),
        tool: "list_issues".to_string(),
        arguments_json: "{}".to_string(),
        credential: Some(bearer()),
    };
    let bytes = old.encode_to_vec();

    let received = InvokeToolRequest::decode(bytes.as_slice()).expect("decodes");
    assert_eq!(received.server, "github");
    assert_eq!(received.credential, Some(bearer()));
    assert_eq!(received.server_url, "");
    assert!(received.credential_headers.is_empty());

    let current = InvokeToolRequest {
        execution_id: old.execution_id.clone(),
        tenant_id: old.tenant_id.clone(),
        acting: None,
        server: old.server.clone(),
        tool: old.tool.clone(),
        arguments_json: old.arguments_json.clone(),
        credential: old.credential.clone(),
        server_url: String::new(),
        credential_headers: Vec::new(),
        policy: None,
    };
    assert_eq!(
        current.encode_to_vec(),
        bytes,
        "an empty url and no substituted headers are on the wire"
    );
}

#[test]
fn bound_server_round_trips_the_url_and_the_substituted_headers() {
    let sent = BoundServer {
        server: "notes".to_string(),
        credential: None,
        server_url: "https://mcp.example.com/mcp".to_string(),
        credential_headers: substituted(),
    };

    let bytes = sent.encode_to_vec();
    let received = BoundServer::decode(bytes.as_slice()).expect("decodes");
    assert_eq!(received, sent);

    let witness = OwnServerOnBound::decode(bytes.as_slice()).expect("field numbers");
    assert_eq!(witness.server_url, sent.server_url);
    assert_eq!(witness.credential_headers, sent.credential_headers);
}

#[test]
fn a_bound_server_encoded_before_the_fields_existed_decodes_with_them_empty() {
    let old = BoundServerBeforeOwnServer {
        server: "github".to_string(),
        credential: Some(bearer()),
    };
    let bytes = old.encode_to_vec();

    let received = BoundServer::decode(bytes.as_slice()).expect("decodes");
    assert_eq!(received.server, "github");
    assert_eq!(received.credential, Some(bearer()));
    assert_eq!(received.server_url, "");
    assert!(received.credential_headers.is_empty());

    let current = BoundServer {
        server: old.server.clone(),
        credential: old.credential.clone(),
        server_url: String::new(),
        credential_headers: Vec::new(),
    };
    assert_eq!(current.encode_to_vec(), bytes);
}
