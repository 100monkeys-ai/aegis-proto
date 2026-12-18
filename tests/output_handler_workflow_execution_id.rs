//! `InvokeOutputHandlerRequest.workflow_execution_id` (AEGIS security audit
//! 015, item D): a workflow state with no agent execution of its own (a
//! ParallelAgents or ContainerRun state) names the workflow execution its
//! output handler belongs to, so the handler runs as the workflow's starter
//! rather than with no identity.

use aegis_orchestrator_proto::aegis::runtime::v1::InvokeOutputHandlerRequest;
use prost::Message;

#[test]
fn an_output_handler_request_carries_the_workflow_execution_id() {
    let sent = InvokeOutputHandlerRequest {
        execution_id: String::new(),
        tenant_id: "zaru-consumer".to_string(),
        final_output: "{}".to_string(),
        handler_config_json: r#"{"type":"agent"}"#.to_string(),
        intent: None,
        workflow_execution_id: Some("2c3d4e5f-6071-4829-93a4-b5c6d7e8f901".to_string()),
    };
    let received = InvokeOutputHandlerRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}
