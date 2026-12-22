//! A ContainerRun step carries its state's security fields (AEGIS ADR-087
//! D5; aegis-architecture ITEM-7): the user it runs as and whether its root
//! filesystem is read-only. They are additive fields (20, 21), so a sender
//! that writes neither is read as before: the image's user, a writable root.

use aegis_orchestrator_proto::aegis::runtime::v1::ExecuteContainerRunRequest;
use prost::Message;

#[test]
fn a_container_run_step_carries_its_user_and_read_only_root() {
    let sent = ExecuteContainerRunRequest {
        execution_id: "0b6f4c1e-8d2a-4f5b-9c3d-7e1a2b3c4d5e".to_string(),
        state_name: "EXECUTE_CODE".to_string(),
        run_as_user: "65534:65534".to_string(),
        read_only_root_filesystem: true,
        ..Default::default()
    };
    let received =
        ExecuteContainerRunRequest::decode(sent.encode_to_vec().as_slice()).expect("decodes");
    assert_eq!(received.run_as_user, "65534:65534");
    assert!(received.read_only_root_filesystem);
}

#[test]
fn a_step_that_names_neither_keeps_the_image_user_and_a_writable_root() {
    let received = ExecuteContainerRunRequest::decode(
        ExecuteContainerRunRequest {
            state_name: "BUILD".to_string(),
            ..Default::default()
        }
        .encode_to_vec()
        .as_slice(),
    )
    .expect("decodes");
    assert!(received.run_as_user.is_empty());
    assert!(!received.read_only_root_filesystem);
}
