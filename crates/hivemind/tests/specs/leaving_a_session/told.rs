#![cfg(test)]

use std::time::{Duration, Instant};

use super::{LeftSession, assert_ends_without_a_word, left_with, told_the_leaving_of};
use crate::agent::TestAgent;
use crate::companions::{Accompanied, OpenSession, hook_on};
use crate::hook_of_claude_code::ATTENDED;
use crate::server::Reply;
use crate::session::Session;
use crate::session_on_the_record::{EMPTY_LIST, S, SESSION_OF_W, VARIABLE_OF_THE_SESSION};

const HOLDS_A_WORK: &str = r#"{"yours":[{"name":"move-the-button"}],"others":[],"free":[]}"#;

#[test]
fn a_person_leaves() {
    for list in [HOLDS_A_WORK, EMPTY_LIST] {
        let left = LeftSession::answered_with(vec![Reply::taken()]);
        left.server.answers_each_list_with(Reply::of(200, list));

        assert_ends_without_a_word(&left.is_left());

        assert_eq!(left.said(), [told_the_leaving_of(S)]);
    }
}

#[test]
fn a_session_that_had_clear() {
    let left = LeftSession::answered_with(vec![Reply::taken()]);

    let hook = left_with(left.hook().env(VARIABLE_OF_THE_SESSION, SESSION_OF_W));

    assert_ends_without_a_word(&hook);
    assert_eq!(left.said(), [told_the_leaving_of(SESSION_OF_W)]);
}

#[test]
fn a_session_through_a_bridge() {
    let left = LeftSession {
        open: OpenSession::with_the_arguments(&["--sdk-url", "https://bridge.example/s/1"]),
        ..LeftSession::answered_with(vec![Reply::taken()])
    };

    let hook = left_with(left.hook().env(ATTENDED, "0"));

    assert_ends_without_a_word(&hook);
    assert_eq!(left.said(), [told_the_leaving_of(S)]);
}

#[test]
fn both_are_off() {
    let left = LeftSession::answered_with(vec![Reply::taken()]);
    left.computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false,"remind":false"#);

    assert_ends_without_a_word(&left.is_left());

    assert_eq!(left.said(), [told_the_leaving_of(S)]);
}

#[test]
fn the_leaving_begins_at_once() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::silence(), Reply::taken()],
        TestAgent::that_starts_a_session(),
    );
    let accompanied = Accompanied::on(&session.computer);
    session.next_question();
    let began = Instant::now();

    let hook = left_with(&mut hook_on(
        &session.computer,
        &accompanied.session.process,
    ));

    assert_ends_without_a_word(&hook);
    let arrival = session.server.next();
    assert_eq!(arrival.said, told_the_leaving_of(S));
    let waited = arrival.at - began;
    assert!(waited < Duration::from_secs(1), "{waited:?}");
}
