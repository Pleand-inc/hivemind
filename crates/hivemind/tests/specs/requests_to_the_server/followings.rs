#![cfg(test)]

use std::collections::BTreeSet;
use std::fs;
use std::ops::Range;
use std::thread;
use std::time::Duration;

use super::certificates::Authority;
use super::record_commands::output_of;
use super::redirects::redirect;
use super::waiting::{ServerThatTakesNoConnection, head_without_a_body, slowly};
use crate::agent::TestAgent;
use crate::companions::{Accompanied, hook_on, within_a_pause_of};
use crate::following_a_cleared_session::{
    HOLDS_MOVE_THE_BUTTON, NOT_KNOWN, NOT_PASSED_ON, R, U, Window, asked_for_the_works_of,
    beginning_after_a_clear, beginning_with, cleared, first_line_of, followed, passed_on,
    reminder_of, sessions_named_in, sessions_of_a_window,
};
use crate::runs::Ran;
use crate::server::{Reply, TestServer, Then, answer};
use crate::session::Session;
use crate::session_on_the_record::{NAME, S, assert_holds_each};
use crate::telling_a_session_its_works::assert_says_that_no_works_were_read;
use crate::work::KEY;

const HEAD: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n";
const LIMITS: Range<Duration> = Duration::from_millis(4_900)..Duration::from_secs(7);
const GROUP_WITH_THE_WORK: &str = "Held by this session:\n  move-the-button\n";

impl Window {
    fn whose_server_is_at(end_of_the_address: &str) -> Self {
        let window = Self::answered_with(vec![passed_on()]);
        window.moves_to(&format!("{}{end_of_the_address}", window.server.address()));
        window
    }

    fn moves_to(&self, address: &str) {
        self.computer
            .replace_in_the_settings(&self.server.address(), address);
    }

    fn follows(&self) -> Ran {
        self.is_cleared_of(S);
        self.begins_after_a_clear(R)
    }
}

#[test]
fn one_session_was_cleared() {
    let window = Window::whose_server_is_at("/hivemind");
    let folder = window.computer.home().join("Users/ada/engine");
    fs::create_dir_all(&folder).unwrap();
    window.is_cleared_of(S);

    reminder_of(&beginning_after_a_clear(R, window.hook().current_dir(&folder)).ended());

    let process = window.open.number();
    let requests = window.server.seen().requests;
    let [request] = &requests[..] else {
        panic!("{requests:?}")
    };
    assert_eq!(
        request.line,
        format!("PATCH /hivemind/sessions/{R} HTTP/1.1")
    );
    assert_eq!(request.body, format!(r#"{{"earlier":["{S}"]}}"#));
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
    let learned = format!("{} {headers:?} {}", request.line, request.body)
        .replace(S, "S")
        .replace(R, "R");
    assert_eq!(learned.matches(KEY).count(), 1, "{learned}");
    for secret in [
        "/Users/ada",
        NAME,
        "clear",
        &output_of("hostname", &[]),
        &process,
        &output_of("id", &["-un"]),
    ] {
        assert_ne!(secret, "");
        assert!(!learned.contains(secret), "{secret} is in {learned}");
    }
}

#[test]
fn two_sessions_were_cleared() {
    let window = Window::answered_with(vec![Reply::silence()]);
    window.follows();
    window.is_cleared_of(R);

    assert_eq!(window.sessions_that_the_next_names(), [S, R]);
}

#[test]
fn more_sessions_were_cleared_than_a_following_names() {
    let window = Window::answered_with(vec![Reply::of(500, ""); 59]);
    let cleared = sessions_of_a_window(60);
    let (last, before) = cleared.split_last().unwrap();
    for session in before {
        window.begins_after_a_clear(session);
        window.is_cleared_of(session);
    }
    window.begins_after_a_clear(last);
    window.is_cleared_of(last);

    let named = window.sessions_that_the_next_names();

    assert_eq!(named.len(), 50);
    assert_eq!(named.iter().collect::<BTreeSet<_>>().len(), 50, "{named:?}");
    assert!(named.contains(last), "{named:?}");
}

#[test]
fn the_later_session_is_cleared_before_its_following() {
    let window = Window::answered_with(vec![passed_on()]);
    window.is_cleared_of(S);
    window.is_cleared_of(R);

    window.begins_after_a_clear(R);

    assert_eq!(window.server.next_arrival(), followed(R, &[S]));
    assert_eq!(window.sessions_that_the_next_names(), [R]);
}

fn reminder_after_the_answer(following: Reply) -> String {
    let window = Window::answered_with(vec![following]);
    reminder_of(&window.follows())
}

#[test]
fn a_list() {
    for (not_read, is_known) in [
        ("", true),
        (r#","notRead":[]"#, true),
        (r#","notRead":["Acme"]"#, false),
    ] {
        let list =
            HOLDS_MOVE_THE_BUTTON.replace(r#""free":[]"#, &format!(r#""free":[]{not_read}"#));

        let reminder = reminder_after_the_answer(Reply::of(200, &list));

        assert_holds_each(&reminder, &[GROUP_WITH_THE_WORK]);
        let line = first_line_of(&reminder);
        assert_eq!(line.contains("holds the works"), is_known, "{line}");
        assert_eq!(line.contains(NOT_KNOWN), !is_known, "{line}");
    }
}

fn assert_that_no_list_came(following: Reply, what_became_of_the_works: &str) {
    let window = Window::answered_with(vec![following]);

    let reminder = reminder_of(&window.follows());

    assert_eq!(
        window.server.arrivals_since_the_last_look(),
        [followed(R, &[S]), asked_for_the_works_of(R)]
    );
    assert_holds_each(first_line_of(&reminder), &[what_became_of_the_works]);
}

#[test]
fn refusals() {
    for status in [404, 409] {
        for body in ["", HOLDS_MOVE_THE_BUTTON] {
            assert_that_no_list_came(Reply::of(status, body), NOT_PASSED_ON);
        }
    }
}

#[test]
fn an_earlier_session_is_cleared_once_more() {
    for answer in [Reply::of(409, ""), passed_on()] {
        let window = Window::answered_with(vec![answer]);
        window.follows();
        beginning_with(r#","source":"resume""#, S, &mut window.hook()).ended();
        window.is_cleared_of(S);

        assert_eq!(window.sessions_that_the_next_names(), [S]);
    }
}

#[test]
fn other_answers() {
    for status in [201, 204, 400, 401, 403, 500, 503] {
        let body = if status == 204 {
            ""
        } else {
            HOLDS_MOVE_THE_BUTTON
        };
        assert_that_no_list_came(Reply::of(status, body), NOT_KNOWN);
    }
    let too_large = format!(
        "{HOLDS_MOVE_THE_BUTTON}{}",
        " ".repeat(1_000_001 - HOLDS_MOVE_THE_BUTTON.len())
    );
    for body in [
        "no JSON",
        r#"{"others":[],"free":[]}"#,
        r#"{"yours":[],"free":[]}"#,
        r#"{"yours":[],"others":[]}"#,
        &too_large,
    ] {
        assert_that_no_list_came(Reply::of(200, body), NOT_KNOWN);
    }
    let elsewhere = redirect(307, "https://elsewhere.example/works");
    for answer in [elsewhere, Reply::closed()] {
        assert_that_no_list_came(answer, NOT_KNOWN);
    }
}

fn assert_given_up_after_5_seconds(ran: &Ran) {
    let reminder = reminder_of(ran);
    assert_holds_each(first_line_of(&reminder), &[NOT_KNOWN]);
    assert_says_that_no_works_were_read(
        reminder.lines().last().unwrap(),
        &["The server gave no answer within 5 seconds."],
    );
    assert!(LIMITS.contains(&ran.lasted), "{:?}", ran.lasted);
}

#[test]
fn an_answer_to_a_following_that_does_not_come() {
    thread::scope(|scope| {
        for reply in [
            Reply::silence(),
            head_without_a_body(),
            slowly(HEAD, vec![b' '; 100]),
        ] {
            scope.spawn(|| {
                let window = Window::answered_with(vec![reply]);

                assert_given_up_after_5_seconds(&window.follows());

                assert_eq!(
                    window.server.arrivals_since_the_last_look(),
                    [followed(R, &[S])]
                );
            });
        }
        scope.spawn(|| {
            let server = ServerThatTakesNoConnection::new();
            let window = Window::answered_with(Vec::new());
            window.moves_to(&server.address);

            assert_given_up_after_5_seconds(&window.follows());
        });
    });
}

#[test]
fn what_a_following_leaves_of_the_5_seconds() {
    let failed_after_3_seconds = Reply {
        at_once: Vec::new(),
        then: Then::After(Duration::from_secs(3), answer(500, "")),
    };
    let window = Window::answered_with(vec![failed_after_3_seconds]);
    window.server.answers_each_list_with(Reply::silence());

    let ran = window.follows();

    assert_given_up_after_5_seconds(&ran);
    assert_eq!(
        window.server.arrivals_since_the_last_look(),
        [followed(R, &[S]), asked_for_the_works_of(R)]
    );
}

#[test]
fn a_following_on_the_way_to_the_server() {
    let second = TestServer::with(Vec::new());
    let behind_a_proxy = Window::answered_with(vec![passed_on()]);
    behind_a_proxy.is_cleared_of(S);
    let mut hook = behind_a_proxy.hook();
    beginning_after_a_clear(R, hook.env("ALL_PROXY", second.address())).ended();
    assert_eq!(
        behind_a_proxy.server.arrivals_since_the_last_look(),
        [followed(R, &[S])]
    );

    let elsewhere = format!("{}/sessions/{R}", second.address());
    assert_that_no_list_came(redirect(307, &elsewhere), NOT_KNOWN);
    assert_eq!(second.seen().connections, 0);

    let server = Authority::new().server_for("localhost");
    let window = Window::answered_with(Vec::new());
    window.moves_to(&server.address_over_tls());
    let reminder = reminder_of(&window.follows());
    assert_holds_each(first_line_of(&reminder), &[NOT_KNOWN, "certificate"]);
    assert_eq!(server.seen().requests.len(), 0);
}

#[test]
fn a_following_at_two_addresses_of_the_server() {
    for (end_of_the_address, before) in [("", ""), ("/hivemind/", "/hivemind")] {
        let window = Window::whose_server_is_at(end_of_the_address);

        window.follows();

        assert_eq!(
            window.server.next_arrival(),
            format!(r#"PATCH {before}/sessions/{R} {{"earlier":["{S}"]}}"#)
        );
    }
}

#[test]
fn a_pause_that_is_named_to_a_following() {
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
    let window = Accompanied::quickly_on(&session.computer);
    let hook = || hook_on(&session.computer, &window.session.process);
    cleared(S, &mut hook());

    beginning_after_a_clear(R, &mut hook()).ended();
    cleared(R, &mut hook());
    beginning_after_a_clear(U, &mut hook()).ended();

    let arrivals = session.server.arrivals_since_the_last_look();
    assert_eq!(
        arrivals[..3],
        [
            followed(R, &[S]),
            asked_for_the_works_of(R),
            followed(U, &[S, R])
        ]
    );
    assert_eq!(sessions_named_in(&arrivals[3..]), [""; 0]);
    let gone = session.next_question().at - first.at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
}
