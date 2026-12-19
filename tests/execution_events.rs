//! `ExecutionEvents` (AEGIS ADR-170 D1, CLAUSE-972): the temporal worker
//! reports a run's events to the orchestrator over gRPC. Each request names
//! the execution, its tenant, its per-execution sequence and when the worker
//! observed it, and carries one of the event kinds the worker sends, the
//! running-states report (entered and exited), a cancellation with its reason
//! and a concurrency wait among them (ADR-050 Update E4). Step output travels
//! on its own RPC, ordered within one attempt of one step (ADR-050 Update E5).

use aegis_orchestrator_proto::aegis::execution_events::v1::execution_events_server::ExecutionEvents;
use aegis_orchestrator_proto::aegis::execution_events::v1::publish_execution_event_request::Event;
use aegis_orchestrator_proto::aegis::execution_events::v1::{
    ContainerRunCompleted, ContainerRunFailed, ContainerRunOutput, ContainerRunStarted,
    HumanInputRequested, OutputStream, PublishContainerRunOutputRequest,
    PublishExecutionEventRequest, RefinementApplied, SubworkflowCompleted, SubworkflowFailed,
    SubworkflowTriggered, WorkflowConcurrencyWaiting, WorkflowExecutionCancelled,
    WorkflowExecutionCompleted, WorkflowExecutionFailed, WorkflowExecutionStarted,
    WorkflowIterationCompleted, WorkflowIterationFailed, WorkflowIterationStarted,
    WorkflowStateEntered, WorkflowStateExited, WorkflowStateVisitLimitExceeded,
};
use prost::Message;

/// The service declares both RPCs: this does not compile without them.
#[allow(dead_code)]
fn the_service_declares_publish_and_publish_output<T: ExecutionEvents>() {
    let _ = T::publish;
    let _ = T::publish_output;
}

const EXECUTION: &str = "0b6f4c1e-8d2a-4f5b-9c3d-7e1a2b3c4d5e";
const TENANT: &str = "tenant-acme";

fn request(sequence: u64, event: Event) -> PublishExecutionEventRequest {
    PublishExecutionEventRequest {
        execution_id: EXECUTION.to_string(),
        tenant_id: TENANT.to_string(),
        sequence,
        observed_at: "2026-12-19T21:04:05.123Z".to_string(),
        event: Some(event),
    }
}

/// One of every kind, so a kind added to the oneof without a case here, or a
/// kind removed, fails to build.
fn every_kind() -> Vec<Event> {
    let kinds = vec![
        Event::WorkflowExecutionStarted(WorkflowExecutionStarted {
            workflow_id: "7a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d".to_string(),
        }),
        Event::WorkflowStateEntered(WorkflowStateEntered {
            state_name: "BUILD".to_string(),
        }),
        Event::WorkflowStateExited(WorkflowStateExited {
            state_name: "APPROVE".to_string(),
            output_json: r#"{"status":"success","answered_by":"jo@example.com"}"#.to_string(),
        }),
        Event::WorkflowIterationStarted(WorkflowIterationStarted {
            iteration_number: 2,
        }),
        Event::WorkflowIterationCompleted(WorkflowIterationCompleted {
            iteration_number: 2,
            output_json: r#""done""#.to_string(),
        }),
        Event::WorkflowIterationFailed(WorkflowIterationFailed {
            iteration_number: 3,
            error: "the agent timed out".to_string(),
        }),
        Event::RefinementApplied(RefinementApplied {
            agent_id: "5c6d7e8f-9a0b-4c1d-8e2f-3a4b5c6d7e8f".to_string(),
            iteration_number: 2,
            code_diff: "score 0.4: the tests do not run".to_string(),
        }),
        Event::WorkflowStateVisitLimitExceeded(WorkflowStateVisitLimitExceeded {
            state_name: "RETRY".to_string(),
            max_visits: 5,
            actual_visits: 5,
        }),
        Event::WorkflowExecutionCompleted(WorkflowExecutionCompleted {
            final_blackboard_json: r#"{"BUILD":{"status":"success"}}"#.to_string(),
            final_output_json: Some(r#"{"ok":true}"#.to_string()),
            artifacts: vec!["dist/app.tar".to_string()],
            final_state: Some("END".to_string()),
            skipped_states: vec!["DEPLOY".to_string()],
        }),
        Event::WorkflowExecutionFailed(WorkflowExecutionFailed {
            error: "BUILD failed and DEPLOY needs it".to_string(),
            final_blackboard_json: Some("{}".to_string()),
            final_output_json: None,
            final_state: Some("BUILD".to_string()),
        }),
        Event::WorkflowExecutionCancelled(WorkflowExecutionCancelled {
            reason: "superseded by 9d8c7b6a-5f4e-4d3c-8b2a-1f0e9d8c7b6a".to_string(),
            final_blackboard_json: Some("{}".to_string()),
            final_state: Some("DEPLOY".to_string()),
        }),
        Event::WorkflowConcurrencyWaiting(WorkflowConcurrencyWaiting {
            group: "deploy-production".to_string(),
            holder_execution_id: "1a2b3c4d-5e6f-4a7b-8c9d-0e1f2a3b4c5d".to_string(),
            state_name: Some("DEPLOY".to_string()),
        }),
        Event::SubworkflowTriggered(SubworkflowTriggered {
            child_execution_id: "2b3c4d5e-6f7a-4b8c-9d0e-1f2a3b4c5d6e".to_string(),
            child_workflow_id: "3c4d5e6f-7a8b-4c9d-8e1f-2a3b4c5d6e7f".to_string(),
            mode: "blocking".to_string(),
            parent_state_name: "RELEASE".to_string(),
        }),
        Event::SubworkflowCompleted(SubworkflowCompleted {
            child_execution_id: "2b3c4d5e-6f7a-4b8c-9d0e-1f2a3b4c5d6e".to_string(),
            result_key: "release".to_string(),
        }),
        Event::SubworkflowFailed(SubworkflowFailed {
            child_execution_id: "2b3c4d5e-6f7a-4b8c-9d0e-1f2a3b4c5d6e".to_string(),
            error: "the child run failed".to_string(),
        }),
        Event::HumanInputRequested(HumanInputRequested {
            state_name: "APPROVE".to_string(),
            prompt: "Deploy 1.4.2 to production?".to_string(),
            default_response: Some("reject".to_string()),
            responses: vec!["approve".to_string(), "reject".to_string()],
            expires_at: Some("2026-12-20T21:04:05.123Z".to_string()),
        }),
        Event::ContainerRunStarted(ContainerRunStarted {
            state_name: "TEST".to_string(),
            step_name: "test (linux, 1.98)".to_string(),
            image: "rust:1.98".to_string(),
        }),
        Event::ContainerRunCompleted(ContainerRunCompleted {
            state_name: "TEST".to_string(),
            step_name: "test (linux, 1.98)".to_string(),
            exit_code: 0,
            duration_ms: 81_250,
        }),
        Event::ContainerRunFailed(ContainerRunFailed {
            state_name: "TEST".to_string(),
            step_name: "test (linux, nightly)".to_string(),
            exit_code: None,
            error: "the step timed out after 600 s".to_string(),
            duration_ms: 600_000,
        }),
    ];
    for kind in &kinds {
        match kind {
            Event::WorkflowExecutionStarted(_)
            | Event::WorkflowStateEntered(_)
            | Event::WorkflowStateExited(_)
            | Event::WorkflowIterationStarted(_)
            | Event::WorkflowIterationCompleted(_)
            | Event::WorkflowIterationFailed(_)
            | Event::RefinementApplied(_)
            | Event::WorkflowStateVisitLimitExceeded(_)
            | Event::WorkflowExecutionCompleted(_)
            | Event::WorkflowExecutionFailed(_)
            | Event::WorkflowExecutionCancelled(_)
            | Event::WorkflowConcurrencyWaiting(_)
            | Event::SubworkflowTriggered(_)
            | Event::SubworkflowCompleted(_)
            | Event::SubworkflowFailed(_)
            | Event::HumanInputRequested(_)
            | Event::ContainerRunStarted(_)
            | Event::ContainerRunCompleted(_)
            | Event::ContainerRunFailed(_) => {}
        }
    }
    kinds
}

#[test]
fn every_event_kind_round_trips_with_its_execution_tenant_sequence_and_time() {
    let kinds = every_kind();
    assert_eq!(kinds.len(), 19);
    for (index, event) in kinds.into_iter().enumerate() {
        let sent = request(index as u64 + 1, event);
        let received =
            PublishExecutionEventRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
        assert_eq!(received, sent);
        assert_eq!(received.execution_id, EXECUTION);
        assert_eq!(received.tenant_id, TENANT);
        assert_eq!(received.sequence, index as u64 + 1);
        assert!(received.event.is_some());
    }
}

#[test]
fn a_cancellation_carries_the_run_that_superseded_it() {
    let sent = request(
        7,
        Event::WorkflowExecutionCancelled(WorkflowExecutionCancelled {
            reason: "superseded by 9d8c7b6a-5f4e-4d3c-8b2a-1f0e9d8c7b6a".to_string(),
            ..Default::default()
        }),
    );
    let received =
        PublishExecutionEventRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    let Some(Event::WorkflowExecutionCancelled(cancelled)) = received.event else {
        panic!("not a cancellation: {:?}", received.event);
    };
    assert_eq!(
        cancelled.reason,
        "superseded by 9d8c7b6a-5f4e-4d3c-8b2a-1f0e9d8c7b6a"
    );
}

#[test]
fn an_output_chunk_names_its_step_attempt_stream_and_sequence_and_keeps_raw_bytes() {
    // A chunk boundary inside "é" (0xC3 0xA9): the bytes arrive as sent.
    let sent = PublishContainerRunOutputRequest {
        execution_id: EXECUTION.to_string(),
        tenant_id: TENANT.to_string(),
        observed_at: "2026-12-19T21:04:06.000Z".to_string(),
        output: Some(ContainerRunOutput {
            state_name: "TEST".to_string(),
            visit: 2,
            step_name: "test (linux, 1.98)".to_string(),
            attempt: 1,
            stream: OutputStream::Stderr as i32,
            sequence: 41,
            data: b"warning: caf\xC3".to_vec(),
        }),
    };
    let received =
        PublishContainerRunOutputRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received, sent);
    let output = received.output.expect("output");
    assert_eq!(output.stream(), OutputStream::Stderr);
    assert_eq!(output.data.last(), Some(&0xC3));
}
