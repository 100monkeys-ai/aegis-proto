//! `PlatformIdentity.IssuePlatformCertificate` (AEGIS ADR-171 D1, Update of
//! 2026-12-19 U3 and U4): a platform service asks the orchestrator for its
//! certificate with a CSR. Its first one, in Kubernetes, carries its pod's
//! service-account token and no client certificate; a renewal at half-life
//! comes over the service's current mutual-TLS session and carries no token.
//! The answer is the certificate, the platform trust bundle, and when the
//! certificate expires.

use aegis_orchestrator_proto::aegis::platform_identity::v1::platform_identity_server::PlatformIdentity;
use aegis_orchestrator_proto::aegis::platform_identity::v1::{
    IssuePlatformCertificateRequest, IssuePlatformCertificateResponse,
};
use prost::Message;

/// The service declares the RPC: this does not compile without it.
#[allow(dead_code)]
fn the_service_declares_issue_platform_certificate<T: PlatformIdentity>() {
    let _ = T::issue_platform_certificate;
}

#[test]
fn a_first_request_carries_a_csr_and_a_service_account_token() {
    let sent = IssuePlatformCertificateRequest {
        csr_der: vec![0x30, 0x82, 0x01, 0x0a],
        service_account_token: Some("eyJhbGciOiJSUzI1NiJ9.e30.c2ln".to_string()),
    };
    let received =
        IssuePlatformCertificateRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}

#[test]
fn a_renewal_carries_a_csr_alone() {
    let sent = IssuePlatformCertificateRequest {
        csr_der: vec![0x30, 0x82],
        service_account_token: None,
    };
    let received =
        IssuePlatformCertificateRequest::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received.service_account_token, None);
}

#[test]
fn the_answer_is_the_certificate_the_trust_bundle_and_the_expiry() {
    let sent = IssuePlatformCertificateResponse {
        certificate_pem: "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----\n"
            .to_string(),
        trust_bundle_pem: "-----BEGIN CERTIFICATE-----\nMIIC\n-----END CERTIFICATE-----\n"
            .to_string(),
        not_after: "2026-12-20T21:04:05Z".to_string(),
    };
    let received =
        IssuePlatformCertificateResponse::decode(sent.encode_to_vec().as_slice()).unwrap();
    assert_eq!(received, sent);
}
