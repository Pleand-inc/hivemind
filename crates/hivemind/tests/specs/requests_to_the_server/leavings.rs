#![cfg(test)]

use std::fs;
use std::ops::Range;
use std::thread;
use std::time::Duration;

use hivemind::identifier::Identifier;
use hivemind::requests::LONGEST_WAIT_OF_A_HOOK;
use hivemind::requests::ReceptionOfALeaving::{self, NoLeavingsKnown, Taken};
use hivemind::tell::server_of_this_computer;

use super::certificates::Authority;
use super::record_commands::output_of;
use super::redirects::redirect;
use super::waiting::{ServerThatTakesNoConnection, head_without_a_body, slowly};
use crate::agent::TestAgent;
use crate::companions::{Accompanied, OpenSession, hook_on, within_a_pause_of};
use crate::following_a_cleared_session::{R, Window};
use crate::leaving_a_session::{
    LeftSession, assert_ends_without_a_word, assert_says_that_it_is_not_known, left_with,
    told_the_leaving_of,
};
use crate::runs::Ran;
use crate::server::{Reply, TestServer};
use crate::session::Session;
use crate::session_on_the_record::{
    NAME, S, VARIABLE_OF_THE_SESSION, computer_of_the_record_at, line_of_a_failure,
};
use crate::work::KEY;

const HEAD: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n";
const LIMITS: Range<Duration> = Duration::from_millis(4_900)..Duration::from_secs(7);

impl LeftSession {
    fn whose_server_is_at(end_of_the_address: &str) -> Self {
        let left = Self::answered_with(vec![Reply::taken()]);
        let address = left.server.address();
        left.computer
            .replace_in_the_settings(&address, &format!("{address}{end_of_the_address}"));
        left
    }
}

#[test]
fn a_person_leaves() {
    let left = LeftSession::whose_server_is_at("/hivemind");
    let folder = left.computer.home().join("Users/ada/engine");
    fs::create_dir_all(&folder).unwrap();

    assert_ends_without_a_word(&left_with(left.hook().current_dir(&folder)));

    let process = left.open.number();
    let requests = left.server.seen().requests;
    let [request] = &requests[..] else {
        panic!("{requests:?}")
    };
    assert_eq!(
        request.line,
        format!("PATCH /hivemind/sessions/{S} HTTP/1.1")
    );
    assert_eq!(request.body, r#"{"state":"left"}"#);
    assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
    assert_eq!(
        request.header("content-type"),
        Some("application/merge-patch+json")
    );
    let headers: Vec<_> = request
        .headers
        .iter()
        .filter(|(name, _)| name != "host")
        .collect();
    let learned = format!("{} {headers:?} {}", request.line, request.body).replace(S, "S");
    assert_eq!(learned.matches(KEY).count(), 1, "{learned}");
    for secret in [
        "/Users/ada",
        NAME,
        "prompt_input_exit",
        &output_of("hostname", &[]),
        &process,
        &output_of("id", &["-un"]),
    ] {
        assert_ne!(secret, "");
        assert!(!learned.contains(secret), "{secret} is in {learned}");
    }
}

#[test]
fn a_person_leaves_after_a_clear_that_passed_nothing_on() {
    let window = Window::answered_with(vec![Reply::of(500, "")]);
    let address = window.server.address();
    window
        .computer
        .replace_in_the_settings(&address, &format!("{address}/hivemind"));
    window.is_cleared_of(S);
    window.begins_after_a_clear(R);

    assert_ends_without_a_word(&left_with(window.hook().env(VARIABLE_OF_THE_SESSION, R)));

    let requests = window.server.seen().requests;
    let [.., of_r, of_s] = &requests[..] else {
        panic!("{requests:?}")
    };
    assert_eq!(of_r.line, format!("PATCH /hivemind/sessions/{R} HTTP/1.1"));
    assert_eq!(of_s.line, of_r.line.replace(R, S));
    assert_eq!(of_s.headers, of_r.headers);
    assert_eq!(of_s.body, of_r.body);
}

fn reception_after(reply: Reply) -> Option<ReceptionOfALeaving> {
    let left = LeftSession::answered_with(vec![reply]);
    let mut server = server_of_this_computer(&left.computer.own()).unwrap();

    let reception = server.tell_the_leaving_of(&Identifier::of(S).unwrap(), LONGEST_WAIT_OF_A_HOOK);

    assert_eq!(left.said(), [told_the_leaving_of(S)]);
    reception.ok()
}

#[test]
fn each_status() {
    for (status, body, reception) in [
        (200, "no JSON", Some(Taken)),
        (204, "", Some(Taken)),
        (404, "", Some(NoLeavingsKnown)),
        (307, "", None),
        (400, "", None),
        (401, "", None),
        (409, "", None),
        (500, "", None),
        (503, "", None),
    ] {
        assert_eq!(
            reception_after(Reply::of(status, body)),
            reception,
            "{status}"
        );
    }
    assert_eq!(reception_after(Reply::closed()), None);
}

fn assert_given_up_after_5_seconds(ran: &Ran) {
    assert_says_that_it_is_not_known(ran, "The server gave no answer within 5 seconds. ");
    assert!(LIMITS.contains(&ran.lasted), "{:?}", ran.lasted);
}

#[test]
fn an_answer_to_a_leaving_that_does_not_come() {
    thread::scope(|scope| {
        for reply in [
            Reply::silence(),
            head_without_a_body(),
            slowly(HEAD, vec![b' '; 100]),
        ] {
            scope.spawn(|| {
                let left = LeftSession::answered_with(vec![reply]);

                assert_given_up_after_5_seconds(&left.is_left());

                assert_eq!(left.said(), [told_the_leaving_of(S)]);
            });
        }
        scope.spawn(|| {
            let server = ServerThatTakesNoConnection::new();
            let computer = computer_of_the_record_at(&server.address);
            let open = OpenSession::new();

            assert_given_up_after_5_seconds(&left_with(&mut hook_on(&computer, &open.process)));
        });
    });
}

#[test]
fn a_leaving_on_the_way_to_the_server() {
    let second = TestServer::with(Vec::new());
    let behind_a_proxy = LeftSession::answered_with(vec![Reply::taken()]);
    let mut hook = behind_a_proxy.hook();
    assert_ends_without_a_word(&left_with(hook.env("ALL_PROXY", second.address())));
    assert_eq!(behind_a_proxy.said(), [told_the_leaving_of(S)]);

    let elsewhere = format!("{}/sessions/{S}", second.address());
    let redirected = LeftSession::answered_with(vec![redirect(307, &elsewhere)]);
    assert_says_that_it_is_not_known(&redirected.is_left(), "307");
    assert_eq!(redirected.said(), [told_the_leaving_of(S)]);
    assert_eq!(second.seen().connections, 0);

    let server = Authority::new().server_for("localhost");
    let computer = computer_of_the_record_at(&server.address_over_tls());
    let open = OpenSession::new();
    let hook = left_with(&mut hook_on(&computer, &open.process));
    assert_says_that_it_is_not_known(&hook, "certificate");
    assert_eq!(server.seen().requests.len(), 0);
}

#[test]
fn a_leaving_at_two_addresses_of_the_server() {
    for (end_of_the_address, before) in [("", ""), ("/hivemind/", "/hivemind")] {
        let left = LeftSession::whose_server_is_at(end_of_the_address);

        assert_ends_without_a_word(&left.is_left());

        assert_eq!(
            left.said(),
            [format!(r#"PATCH {before}/sessions/{S} {{"state":"left"}}"#)]
        );
    }
}

#[test]
fn a_pause_that_is_named_to_a_leaving() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![
            Reply::without_a_work(),
            Reply::with_retry_after("600", 503, ""),
        ],
        TestAgent::that_starts_a_session(),
    );
    let _second = Accompanied::quickly_on(&session.computer);
    let first = session.next_question();
    session.computer.waits_for_the_end_of_the_round();
    let open = OpenSession::new();

    let hook = left_with(&mut hook_on(&session.computer, &open.process));

    line_of_a_failure(&hook);
    assert_eq!(session.server.next_arrival(), told_the_leaving_of(S));
    let next = session.next_question();
    let gone = next.at - first.at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
}
