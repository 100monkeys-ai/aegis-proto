//! `NodeConfig.ReadLocalConfig` (AEGIS ADR-073 section 5b): a member asks
//! another for the configuration file it started with.

use aegis_orchestrator_proto::aegis::cluster::v1::SealNodeEnvelope;
use aegis_orchestrator_proto::aegis::node_config::v1::node_config_server::NodeConfig;
use aegis_orchestrator_proto::aegis::node_config::v1::{
    LocalConfigFile, ReadLocalConfigInner, ReadLocalConfigRequest, ReadLocalConfigResponse,
};
use prost::Message;

/// The service declares the RPC: this does not compile without it.
#[allow(dead_code)]
fn the_service_declares_read_local_config<T: NodeConfig>() {
    let _ = T::read_local_config;
}

/// A request carries the same envelope as every other call between members.
#[test]
fn a_request_is_sealed_and_names_the_node_it_asks() {
    let inner = ReadLocalConfigInner {
        target_node_id: "8c4e7f3a-1d2b-4c5e-9f6a-7b8c9d0e1f2a".to_string(),
    };
    let sent = ReadLocalConfigRequest {
        envelope: Some(SealNodeEnvelope {
            payload: inner.encode_to_vec(),
            ..Default::default()
        }),
    };
    let received = ReadLocalConfigRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    let payload = received.envelope.unwrap().payload;
    assert_eq!(
        ReadLocalConfigInner::decode(payload.as_slice()).unwrap(),
        inner
    );
}

/// A node that started without a file is told apart from one whose file is
/// empty.
#[test]
fn no_file_is_not_an_empty_file() {
    let answer = |file| ReadLocalConfigResponse {
        node_id: "n".to_string(),
        file,
    };
    let none = answer(None);
    let empty = answer(Some(LocalConfigFile {
        content: String::new(),
        loaded_at: Some(prost_types::Timestamp {
            seconds: 1_798_000_000,
            nanos: 0,
        }),
    }));
    for sent in [none, empty] {
        let received = ReadLocalConfigResponse::decode(sent.encode_to_vec().as_slice()).unwrap();
        assert_eq!(received, sent);
    }
}
