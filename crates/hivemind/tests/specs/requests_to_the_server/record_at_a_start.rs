#![cfg(test)]

use std::thread;
use std::time::Duration;

use super::certificates::Authority;
use super::redirects::redirect;
use super::waiting::{ServerThatTakesNoConnection, head_without_a_body, slowly};
use crate::companions::{OpenSession, hook_on};
use crate::hook_of_claude_code::said_at_a_start;
use crate::runs::ran_with;
use crate::server::{Reply, Request, TestServer};
use crate::session_on_the_record::{EMPTY_LIST, S, assert_holds_each, computer_of_the_record_at};

const HEAD: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n";

struct Start {
    lasted: Duration,
    to_the_session: String,
}

fn start_with_the_server_at(address: &str, variables: &[(&str, String)]) -> Start {
    let computer = computer_of_the_record_at(address);
    computer.takes_no_work();
    let open = OpenSession::new();
    let mut hook = hook_on(&computer, &open.process);

    let hook = ran_with(hook.envs(variables.iter().cloned()));

    Start {
        lasted: hook.lasted,
        to_the_session: said_at_a_start(&hook).to_the_session.unwrap(),
    }
}

fn assert_given_up_after_5_seconds(address: &str) {
    let start = start_with_the_server_at(address, &[]);

    let limits = Duration::from_millis(4_900)..Duration::from_secs(7);
    assert!(limits.contains(&start.lasted), "{:?}", start.lasted);
    assert_holds_each(
        &start.to_the_session,
        &["were not read", "within 5 seconds"],
    );
}

fn assert_got_one_request_for_the_works(server: TestServer) {
    let requests = server.seen().requests;
    let lines: Vec<_> = requests.iter().map(|request| &request.line).collect();
    assert_eq!(
        lines,
        [&format!("GET /hivemind/works?session={S} HTTP/1.1")]
    );
    let key = requests
        .first()
        .and_then(|one: &Request| one.header("authorization"));
    assert_eq!(key, Some("Bearer k-3f9a"));
}

#[test]
fn an_answer_to_the_hook_that_does_not_come() {
    thread::scope(|scope| {
        for reply in [
            Reply::silence(),
            head_without_a_body(),
            slowly(HEAD, vec![b' '; 100]),
        ] {
            scope.spawn(|| {
                let server = TestServer::with(vec![reply]);

                assert_given_up_after_5_seconds(&server.address());

                assert_eq!(server.seen().connections, 1);
            });
        }
        scope.spawn(|| {
            assert_given_up_after_5_seconds(&ServerThatTakesNoConnection::new().address);
        });
    });
}

#[test]
fn the_hook_and_a_proxy() {
    let second = TestServer::with(Vec::new());
    let server = TestServer::with(vec![Reply::of(200, EMPTY_LIST)]);
    let proxy = [("ALL_PROXY", second.address())];

    let start = start_with_the_server_at(&format!("{}/hivemind", server.address()), &proxy);

    assert_holds_each(&start.to_the_session, &["Held by this session:"]);
    assert_eq!(second.seen().connections, 0);
    assert_got_one_request_for_the_works(server);
}

#[test]
fn the_hook_and_a_redirect() {
    let second = TestServer::with(Vec::new());
    let elsewhere = format!("{}/works", second.address());
    let server = TestServer::with(vec![redirect(307, &elsewhere)]);

    let start = start_with_the_server_at(&format!("{}/hivemind", server.address()), &[]);

    assert_holds_each(&start.to_the_session, &["were not read", "307"]);
    assert_eq!(second.seen().connections, 0);
    assert_got_one_request_for_the_works(server);
}

#[test]
fn the_hook_and_a_certificate_that_the_system_does_not_trust() {
    let server = Authority::new().server_for("localhost");

    let start = start_with_the_server_at(&server.address_over_tls(), &[]);

    assert_holds_each(&start.to_the_session, &["were not read", "certificate"]);
    assert_eq!(server.seen().requests.len(), 0);
}
