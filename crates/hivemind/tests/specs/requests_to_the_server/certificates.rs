#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

use rcgen::{BasicConstraints, Certificate, CertificateParams, DnType, IsCa, Issuer, KeyPair};
use rustls::ServerConfig;
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use tempfile::TempDir;
use ureq::Agent;
use ureq::tls::{Certificate as TrustedCertificate, RootCerts, TlsConfig};

use super::process::process_that_asks;
use crate::agent::TestAgent;
use crate::runs::{computer_at, ran_on};
use crate::server::{Reply, Seen, TestServer};

pub struct Authority {
    certificate: Certificate,
    issuer: Issuer<'static, KeyPair>,
}

impl Authority {
    pub fn new() -> Self {
        let mut wanted = CertificateParams::new(Vec::new()).unwrap();
        wanted.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        wanted
            .distinguished_name
            .push(DnType::CommonName, "The authority of a test");
        let key = KeyPair::generate().unwrap();
        Self {
            certificate: wanted.self_signed(&key).unwrap(),
            issuer: Issuer::new(wanted, key),
        }
    }

    pub fn server_for(&self, host: &str) -> TestServer {
        let key = KeyPair::generate().unwrap();
        let certificate = CertificateParams::new(vec![host.to_owned()])
            .unwrap()
            .signed_by(&key, &self.issuer)
            .unwrap();
        let config = ServerConfig::builder_with_provider(default_provider().into())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![certificate.der().clone()],
                PrivateKeyDer::from(PrivatePkcs8KeyDer::from(key.serialize_der())),
            )
            .unwrap();
        TestServer::over_tls(vec![Reply::with_w(), Reply::taken()], config)
    }

    pub fn file_in(&self, folder: &Path) -> PathBuf {
        let file = folder.join("authorities.pem");
        fs::write(&file, self.certificate.pem()).unwrap();
        file
    }

    fn client_that_trusts_it(&self) -> Agent {
        let root = TrustedCertificate::from_der(self.certificate.der()).to_owned();
        Agent::config_builder()
            .proxy(None)
            .tls_config(
                TlsConfig::builder()
                    .root_certs(RootCerts::new_with_certs(&[root]))
                    .build(),
            )
            .build()
            .new_agent()
    }
}

fn seen_when_the_system_trusts_the_authority_of(host: &str) -> Seen {
    let authority = Authority::new();
    let server = authority.server_for(host);
    let folder = TempDir::new().unwrap();

    process_that_asks(&server.address_over_tls())
        .env("SSL_CERT_FILE", authority.file_in(folder.path()))
        .env_remove("SSL_CERT_DIR")
        .output()
        .unwrap();

    server.seen()
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS takes authorities from the keychain of the person alone"
)]
fn a_certificate_that_the_system_trusts() {
    let seen = seen_when_the_system_trusts_the_authority_of("localhost");

    assert_eq!(seen.requests.len(), 1);
    assert_eq!(
        seen.requests[0].header("authorization"),
        Some("Bearer k-3f9a")
    );
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS takes authorities from the keychain of the person alone"
)]
fn a_certificate_of_another_host() {
    let seen = seen_when_the_system_trusts_the_authority_of("other.example");

    assert_eq!(seen.connections, 1);
    assert_eq!(seen.requests.len(), 0);
}

#[test]
fn a_certificate_that_the_system_does_not_trust() {
    let authority = Authority::new();
    let server = authority.server_for("localhost");
    let agent = TestAgent::that_starts_a_session();

    let ran = ran_on(&computer_at(&server.address_over_tls(), &agent));

    assert_eq!(ran.status, Some(1));
    assert!(ran.errors().contains("certificate"), "{}", ran.errors());
    assert_eq!(agent.works_started(), [""; 0]);
    authority
        .client_that_trusts_it()
        .post(format!("{}/trusted", server.address_over_tls()))
        .send("")
        .unwrap();
    let requests = server.seen().requests;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].line, "POST /trusted HTTP/1.1");
}
