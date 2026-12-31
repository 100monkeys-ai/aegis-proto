//! The network of a run on an edge host (AEGIS ADR-117, Update of
//! 2026-12-23, item 4): the service, and what each end reads of the other.

use aegis_orchestrator_proto::aegis::edge_run::v1::edge_run_network_server::EdgeRunNetwork;
use aegis_orchestrator_proto::aegis::edge_run::v1::{
    from_edge, socket_frame, to_edge, ContainerEnded, EndedFile, FromEdge, Hello, Listens,
    OpenFile, Socket, SocketFrame, ToEdge,
};
use prost::Message;

/// The service declares both RPCs: this does not compile without them.
#[allow(dead_code)]
fn the_service_declares_carry_and_collect<T: EdgeRunNetwork>() {
    let _ = T::carry;
    let _ = T::collect;
}

#[test]
fn what_an_edge_sends_round_trips() {
    for message in [
        from_edge::Message::Hello(Hello {
            ticket: "h.p.s".to_string(),
            signature: vec![1; 64],
        }),
        from_edge::Message::Socket(SocketFrame {
            connection: 1,
            act: Some(socket_frame::Act::Open(Socket::Conn.into())),
        }),
        from_edge::Message::Socket(SocketFrame {
            connection: 3,
            act: Some(socket_frame::Act::OpenFile(OpenFile {
                container_id: "c".to_string(),
                path: 1,
            })),
        }),
        from_edge::Message::ContainerEnded(ContainerEnded {
            container_id: "c".to_string(),
            exit_code: 137,
            stdout: b"out".to_vec(),
            stderr: b"err".to_vec(),
            duration_ms: 1_500,
            error: String::new(),
            files: vec![
                EndedFile {
                    bytes: 1_024,
                    sha256: vec![7; 32],
                    ..Default::default()
                },
                EndedFile {
                    absent: true,
                    ..Default::default()
                },
                EndedFile {
                    not_taken: "it is a link".to_string(),
                    ..Default::default()
                },
            ],
        }),
    ] {
        let sent = FromEdge {
            message: Some(message),
        };
        assert_eq!(
            FromEdge::decode(sent.encode_to_vec().as_slice()).unwrap(),
            sent
        );
    }
}

#[test]
fn what_an_edge_is_sent_round_trips() {
    let sent = ToEdge {
        message: Some(to_edge::Message::Listens(Listens {
            tcp: vec![53, 3128, 443],
            udp: vec![53],
        })),
    };
    assert_eq!(
        ToEdge::decode(sent.encode_to_vec().as_slice()).unwrap(),
        sent
    );
}

/// An end that is told nothing it knows must not take it for a connection.
#[test]
fn an_unknown_socket_is_read_as_unspecified() {
    assert_eq!(Socket::default(), Socket::Unspecified);
    assert!(Socket::try_from(9).is_err());
}
