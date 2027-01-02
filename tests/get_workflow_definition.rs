//! `GetWorkflowDefinition` (zaru ITEM-2063): the temporal worker asks the
//! orchestrator for the definition a run starts on. The orchestrator makes it
//! from the stored workflow record when it is asked, so no second copy of the
//! record is kept anywhere.

use aegis_orchestrator_proto::aegis::runtime::v1::aegis_runtime_server::AegisRuntime;
use aegis_orchestrator_proto::aegis::runtime::v1::{
    GetWorkflowDefinitionRequest, GetWorkflowDefinitionResponse,
};
use prost::Message;

/// A message with no field set.
#[derive(Clone, PartialEq, prost::Message)]
struct Empty {}

/// The request as a caller that knows only the first field sends it.
#[derive(Clone, PartialEq, prost::Message)]
struct RequestWithOnlyTheWorkflow {
    #[prost(string, tag = "1")]
    workflow_id: String,
}

/// The service declares the RPC: this does not compile without it.
#[allow(dead_code)]
fn the_service_declares_get_workflow_definition<T: AegisRuntime>() {
    let _ = T::get_workflow_definition;
}

#[test]
fn a_request_names_the_workflow_and_the_tenant_of_the_run() {
    let sent = GetWorkflowDefinitionRequest {
        workflow_id: "0b6f4c1e-8d2a-4f5b-9c3d-7e1a2b3c4d5e".to_string(),
        tenant_id: "u-7c9e6679".to_string(),
    };

    let received =
        GetWorkflowDefinitionRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");

    assert_eq!(received.workflow_id, "0b6f4c1e-8d2a-4f5b-9c3d-7e1a2b3c4d5e");
    assert_eq!(received.tenant_id, "u-7c9e6679");
    assert_eq!(received, sent);
}

#[test]
fn the_workflow_is_the_first_field_and_the_tenant_the_second() {
    let bytes = RequestWithOnlyTheWorkflow {
        workflow_id: "wf-1".to_string(),
    }
    .encode_to_vec();

    let received = GetWorkflowDefinitionRequest::decode(bytes.as_slice()).expect("decodes");

    assert_eq!(received.workflow_id, "wf-1");
    assert_eq!(received.tenant_id, "");
}

#[test]
fn a_response_carries_the_definition_as_one_json_text() {
    let definition =
        r#"{"workflow_id":"wf-1","name":"review","initial_state":"START","states":{}}"#;
    let sent = GetWorkflowDefinitionResponse {
        definition_json: definition.to_string(),
    };

    let received =
        GetWorkflowDefinitionResponse::decode(sent.encode_to_vec().as_slice()).expect("decodes");

    assert_eq!(received.definition_json, definition);
    assert_eq!(received, sent);
}

#[test]
fn an_empty_response_decodes_with_no_definition() {
    let received = GetWorkflowDefinitionResponse::decode(Empty {}.encode_to_vec().as_slice())
        .expect("decodes");

    assert_eq!(received.definition_json, "");
}
