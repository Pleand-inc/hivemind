#![cfg(test)]

use std::thread;
use std::time::Duration;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::requests_to_the_server::certificates::Authority;
use crate::requests_to_the_server::redirects::redirect;
use crate::requests_to_the_server::waiting::{
    assert_given_up_after_10_seconds, head_without_a_body, slowly,
};
use crate::runs::{Ran, computer_at, ran_with, work_command_on};
use crate::server::{Reply, TestServer, answer, told_as_completed};
use crate::session::{P, Session, assert_kept_for_later, assert_taken};
use crate::work::{KEY, W};

#[test]
fn the_request_of_a_command() {
    for (path, folder) in [
        ("/hivemind", "/hivemind"),
        ("/hivemind/", "/hivemind"),
        ("", ""),
    ] {
        let session = Session::answered(&[204]);
        let address = session.server.address();
        session
            .computer
            .replace_in_the_settings(&address, &format!("{address}{path}"));

        assert_taken(&session.links(P));

        let requests = session.server.seen().requests;
        assert_eq!(requests.len(), 1, "{path:?}");
        let request = &requests[0];
        assert_eq!(
            request.line,
            format!("POST {folder}/works/{W}/steps HTTP/1.1")
        );
        assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
        assert_eq!(request.header("content-type"), Some("application/json"));
        assert!(!request.body.contains(KEY));
        let headers_with_the_key = request
            .headers
            .iter()
            .filter(|(name, value)| name.contains(KEY) || value.contains(KEY));
        assert_eq!(headers_with_the_key.count(), 1);
    }
}

#[test]
fn a_command_passes_over_a_proxy() {
    let second = TestServer::with(Vec::new());
    let session = Session::answered(&[204]);

    let ran = ran_with(
        work_command_on(&session.computer, &["complete", W]).env("ALL_PROXY", second.address()),
    );

    assert_taken(&ran);
    assert_eq!(second.seen().connections, 0);
    assert_eq!(session.said(), [told_as_completed(W)]);
}

#[test]
fn a_command_follows_no_redirect() {
    let second = TestServer::with(vec![Reply::taken()]);
    let session = Session::with(vec![redirect(
        302,
        &format!("{}/works/{W}/steps", second.address()),
    )]);

    assert_kept_for_later(&session.ends_with("complete"));

    assert_eq!(second.seen().connections, 0);
    assert_eq!(session.said(), [told_as_completed(W)]);
}

#[test]
fn a_command_gives_a_silent_server_up() {
    thread::scope(|scope| {
        for reply in [Reply::silence(), slowly(b"", answer(200, ""))] {
            scope.spawn(|| {
                let session = Session::with(vec![reply]);

                let ran = session.ends_with("complete");

                assert_kept_for_later(&ran);
                assert_given_up_after_10_seconds(&ran);
                assert_eq!(session.said(), [told_as_completed(W)]);
            });
        }
    });
}

#[test]
fn an_answer_without_its_body() {
    let session = Session::with(vec![head_without_a_body()]);

    let ran = session.ends_with("complete");

    assert_taken(&ran);
    assert!(ran.lasted < Duration::from_secs(5), "{:?}", ran.lasted);
}

fn computer_with_a_session_at(server: &TestServer) -> Computer {
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_at(&server.address_over_tls(), &agent);
    computer.told_the_start_of(W, State::Started);
    computer
}

fn assert_refused_for_its_certificate(server: TestServer, ran: &Ran) {
    assert_kept_for_later(ran);
    assert!(ran.errors().contains("certificate"), "{}", ran.errors());
    let seen = server.seen();
    assert_eq!(seen.connections, 1);
    assert_eq!(seen.requests.len(), 0);
}

#[test]
fn a_certificate_that_the_system_does_not_trust() {
    let server = Authority::new().server_for("localhost");
    let computer = computer_with_a_session_at(&server);

    let ran = ran_with(&mut work_command_on(&computer, &["complete", W]));

    assert_refused_for_its_certificate(server, &ran);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS takes authorities from the keychain of the person alone"
)]
fn a_certificate_of_another_host() {
    let authority = Authority::new();
    let server = authority.server_for("other.example");
    let computer = computer_with_a_session_at(&server);

    let ran = ran_with(
        work_command_on(&computer, &["complete", W])
            .env("SSL_CERT_FILE", authority.file_in(computer.home())),
    );

    assert_refused_for_its_certificate(server, &ran);
}
