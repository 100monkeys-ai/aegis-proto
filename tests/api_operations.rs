//! `CallApiOperation` and `DescribeApi` (AEGIS ADR-157, Update of
//! 2026-12-30): a provider registration's kind is mapped to the operations of
//! a REST API stored at the gateway. A call that does not say whose
//! registration it serves counts as a workspace's.

use aegis_orchestrator_proto::aegis::seal_gateway::v1::{
    ApiOperation, CallApiOperationRequest, CallApiOperationResponse, CredentialKind,
    DescribeApiRequest, DescribeApiResponse, ProviderCredential, RegistrationOwner,
    ResolvedCredential,
};
use prost::Message;

#[test]
fn an_unsaid_owner_is_not_the_platform() {
    let unsaid = CallApiOperationRequest::decode(&[][..]).expect("decodes");
    assert_eq!(
        unsaid.registration_owner(),
        RegistrationOwner::Unspecified
    );
    assert_ne!(unsaid.registration_owner(), RegistrationOwner::Platform);
    assert!(!unsaid.read_only);
    assert!(unsaid.credential.is_none());

    let unsaid = DescribeApiRequest::decode(&[][..]).expect("decodes");
    assert_eq!(
        unsaid.registration_owner(),
        RegistrationOwner::Unspecified
    );
}

#[test]
fn a_call_round_trips_its_credential_with_the_provider_it_is_for() {
    let sent = CallApiOperationRequest {
        execution_id: "exec-1".to_string(),
        tenant_id: "acme".to_string(),
        api_spec_id: "0d2f6f0c-52f4-4d0e-9f0a-6c1a5b2e7d11".to_string(),
        operation_id: "repos/get".to_string(),
        parameters_json: r#"{"owner":"acme","repo":"web"}"#.to_string(),
        registration_owner: RegistrationOwner::Platform as i32,
        read_only: true,
        credential: Some(ProviderCredential {
            provider: "example".to_string(),
            credential: Some(ResolvedCredential {
                kind: CredentialKind::BearerToken as i32,
                value: "made-for-this-test".to_string(),
            }),
        }),
        slash_parameters: vec!["ref".to_string()],
        ..Default::default()
    };
    let received =
        CallApiOperationRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received, sent);
}

/// A write may succeed with nothing in its answer, which is not an empty
/// object: a read that answers either has no object, and only one of them is
/// JSON.
#[test]
fn an_answer_without_a_body_differs_from_an_empty_object() {
    let without = CallApiOperationResponse {
        status: 204,
        body_json: None,
        message: String::new(),
    };
    let empty = CallApiOperationResponse {
        status: 204,
        body_json: Some("{}".to_string()),
        message: String::new(),
    };
    for sent in [without, empty] {
        let received =
            CallApiOperationResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");
        assert_eq!(received, sent);
    }
}

#[test]
fn a_description_round_trips_each_operation() {
    let sent = DescribeApiResponse {
        operations: vec![ApiOperation {
            operation_id: "repos/get".to_string(),
            method: "GET".to_string(),
            path_parameters: vec!["owner".to_string(), "repo".to_string()],
        }],
        provider: "example".to_string(),
    };
    let received = DescribeApiResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received, sent);
}
