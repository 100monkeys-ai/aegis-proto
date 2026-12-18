//! `ResolvedSecurityPolicy` (AEGIS ADR-168 C3, C7.1): every gateway request
//! made for a run carries the run's resolved security context, so the gateway
//! evaluates exactly that policy and looks nothing up.
//!
//! Each request below is decoded from a witness carrying a policy at the
//! number C7.1 gives it, re-encoded and decoded back: a request that does not
//! hold the field drops it. The witness also holds an allowlist that is
//! present and empty (nothing allowed) beside one that is absent (no
//! restriction), which must stay apart on the wire.

use aegis_orchestrator_proto::aegis::seal_gateway::v1::{
    ExploreApiRequest, InvokeCliRequest, InvokeToolRequest, InvokeWorkflowRequest, ListToolsRequest,
};
use prost::Message;
use std::collections::HashMap;

#[derive(Clone, PartialEq, prost::Message)]
struct StringList {
    #[prost(string, repeated, tag = "1")]
    values: Vec<String>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SubcommandList {
    #[prost(string, repeated, tag = "1")]
    subcommands: Vec<String>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SubcommandAllowlist {
    #[prost(map = "string, message", tag = "1")]
    by_command: HashMap<String, SubcommandList>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct PolicyRateLimit {
    #[prost(uint32, tag = "1")]
    calls: u32,
    #[prost(uint32, tag = "2")]
    per_seconds: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct PolicyCapability {
    #[prost(string, tag = "1")]
    tool_pattern: String,
    #[prost(message, optional, tag = "2")]
    path_allowlist: Option<StringList>,
    #[prost(message, optional, tag = "3")]
    command_allowlist: Option<StringList>,
    #[prost(message, optional, tag = "4")]
    subcommand_allowlist: Option<SubcommandAllowlist>,
    #[prost(message, optional, tag = "5")]
    domain_allowlist: Option<StringList>,
    #[prost(uint64, optional, tag = "6")]
    max_response_size: Option<u64>,
    #[prost(message, optional, tag = "7")]
    rate_limit: Option<PolicyRateLimit>,
    #[prost(uint32, optional, tag = "8")]
    max_concurrent: Option<u32>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct ResolvedSecurityPolicy {
    #[prost(string, tag = "1")]
    name: String,
    #[prost(message, repeated, tag = "2")]
    capabilities: Vec<PolicyCapability>,
    #[prost(string, repeated, tag = "3")]
    deny_list: Vec<String>,
    #[prost(string, tag = "4")]
    cli_egress: String,
}

/// A request reduced to its policy, at the number `TAG` C7.1 gives it.
macro_rules! witness {
    ($name:ident, $tag:literal) => {
        #[derive(Clone, PartialEq, prost::Message)]
        struct $name {
            #[prost(message, optional, tag = $tag)]
            policy: Option<ResolvedSecurityPolicy>,
        }
    };
}
witness!(InvokeToolWitness, "10");
witness!(InvokeWorkflowWitness, "7");
witness!(InvokeCliWitness, "10");
witness!(ExploreApiWitness, "9");
witness!(ListToolsWitness, "4");

fn policy() -> ResolvedSecurityPolicy {
    ResolvedSecurityPolicy {
        name: "zaru-business".to_string(),
        capabilities: vec![
            PolicyCapability {
                tool_pattern: "cmd.run".to_string(),
                path_allowlist: None,
                command_allowlist: Some(StringList {
                    values: vec!["git".to_string()],
                }),
                subcommand_allowlist: Some(SubcommandAllowlist {
                    by_command: HashMap::from([(
                        "git".to_string(),
                        SubcommandList {
                            subcommands: vec!["status".to_string()],
                        },
                    )]),
                }),
                domain_allowlist: Some(StringList { values: vec![] }),
                max_response_size: Some(0),
                rate_limit: Some(PolicyRateLimit {
                    calls: 10,
                    per_seconds: 60,
                }),
                max_concurrent: Some(2),
            },
            PolicyCapability {
                tool_pattern: "web.*".to_string(),
                ..Default::default()
            },
        ],
        deny_list: vec!["fs.delete".to_string()],
        cli_egress: "open".to_string(),
    }
}

/// Decode `witness` into the real request `R`, encode that, and decode the
/// result back into the witness type.
fn through<R: Message + Default, W: Message + Default>(witness: &W) -> W {
    let real = R::decode(witness.encode_to_vec().as_slice()).expect("decode into the request");
    W::decode(real.encode_to_vec().as_slice()).expect("decode back into the witness")
}

#[test]
fn every_gateway_request_for_a_run_carries_its_resolved_policy() {
    let expected = Some(policy());
    assert_eq!(
        through::<InvokeToolRequest, _>(&InvokeToolWitness {
            policy: expected.clone()
        })
        .policy,
        expected,
        "InvokeToolRequest drops the policy"
    );
    assert_eq!(
        through::<InvokeWorkflowRequest, _>(&InvokeWorkflowWitness {
            policy: expected.clone()
        })
        .policy,
        expected,
        "InvokeWorkflowRequest drops the policy"
    );
    assert_eq!(
        through::<InvokeCliRequest, _>(&InvokeCliWitness {
            policy: expected.clone()
        })
        .policy,
        expected,
        "InvokeCliRequest drops the policy"
    );
    assert_eq!(
        through::<ExploreApiRequest, _>(&ExploreApiWitness {
            policy: expected.clone()
        })
        .policy,
        expected,
        "ExploreApiRequest drops the policy"
    );
    assert_eq!(
        through::<ListToolsRequest, _>(&ListToolsWitness {
            policy: expected.clone()
        })
        .policy,
        expected,
        "ListToolsRequest drops the policy"
    );
}

/// An allowlist present and empty allows nothing; an absent one does not
/// restrict. The two stay apart through the request.
#[test]
fn an_empty_allowlist_and_an_absent_one_stay_apart() {
    let back = through::<InvokeCliRequest, _>(&InvokeCliWitness {
        policy: Some(policy()),
    })
    .policy
    .expect("InvokeCliRequest carries the policy");
    let cmd = &back.capabilities[0];
    assert_eq!(
        cmd.path_allowlist, None,
        "an absent allowlist came back present"
    );
    assert_eq!(
        cmd.domain_allowlist,
        Some(StringList { values: vec![] }),
        "an empty allowlist came back absent"
    );
}
