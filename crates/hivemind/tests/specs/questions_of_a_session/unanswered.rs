#![cfg(test)]

use std::fs;
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use crate::server::{Replies, TestServer};
use crate::session_at_a_question::{
    ALLOWS, DENIES, SessionAtAQuestion, answered_after, assert_ended_with,
    assert_that_it_waits_and_printed_nothing, event_with, input_of,
};

const TIME_WITHOUT_AN_ANSWER: Duration = Duration::from_secs(15);
const TIME_AWAY: Duration = Duration::from_secs(10);
const ONE_MORE_THAN_IS_SENT: usize = 65_537;

#[test]
fn a_server_that_cannot_be_reached() {
    let mut waiting = SessionAtAQuestion::new();
    let closed = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    waiting.session.computer.replace_in_the_settings(
        &waiting.session.server.address(),
        &format!("http://{closed}"),
    );
    let mut hook = waiting.asks();
    thread::sleep(TIME_WITHOUT_AN_ANSWER);
    assert!(hook.still_runs());

    waiting.session.server = TestServer::that_goes_on_at(&closed);

    let question = waiting.told_question();
    waiting.session.server.web_says(r#""allow""#, &question);
    assert_ended_with(ALLOWS, &hook.ended());
}

#[test]
fn an_answer_that_is_none() {
    let waiting = SessionAtAQuestion::new();
    let mut hook = waiting.asks();
    let question = waiting.told_question();

    waiting.session.server.web_says(r#""yes""#, &question);

    thread::sleep(TIME_WITHOUT_AN_ANSWER);
    assert!(hook.still_runs());
    waiting.session.server.web_says(r#""allow""#, &question);
    assert_ended_with(ALLOWS, &hook.ended());
}

#[test]
fn a_yes_to_an_input_that_was_cut() {
    let waiting = SessionAtAQuestion::new();
    let hook = waiting.asks_for(&event_with("Bash", &input_of(ONE_MORE_THAN_IS_SENT)));
    let question = waiting.told_question();

    waiting.session.server.web_says(r#""allow""#, &question);

    let requests = waiting.requests_within(TIME_WITHOUT_AN_ANSWER);
    assert!(requests.len() > 1, "{requests:#?}");
    assert_that_it_waits_and_printed_nothing(hook);
}

#[test]
fn a_no_to_an_input_that_was_cut() {
    let waiting = SessionAtAQuestion::new();
    let hook = waiting.asks_for(&event_with("Bash", &input_of(ONE_MORE_THAN_IS_SENT)));
    let question = waiting.told_question();

    waiting.session.server.web_says(r#""deny""#, &question);

    assert_ended_with(DENIES, &hook.ended());
}

#[test]
fn another_server_is_named() {
    let waiting = SessionAtAQuestion::new();
    let first = &waiting.session.server;
    let second = TestServer::that_goes_on_after(Replies::default());
    let mut hook = waiting.asks();
    let question = waiting.first_request_for_an_answer();
    second.web_says(r#""allow""#, &question);
    let computer = &waiting.session.computer;

    computer.replace_in_the_settings(&first.address(), &second.address());
    waiting.lets_the_request_on_its_way_arrive();
    first.web_says(r#""allow""#, &question);

    assert_eq!(waiting.requests_within(TIME_AWAY), [""; 0]);
    assert_eq!(second.arrivals_since_the_last_look(), [""; 0]);
    assert!(hook.still_runs());
    computer.replace_in_the_settings(&second.address(), &first.address());
    assert_ended_with(ALLOWS, &hook.ended());
}

#[test]
fn the_settings_and_the_key_are_away_for_a_time() {
    for name in ["settings.json", "key"] {
        let waiting = SessionAtAQuestion::new();
        let mut hook = waiting.asks();
        let question = waiting.first_request_for_an_answer();
        let file = waiting.session.computer.folder().join(name);
        let aside = waiting.session.computer.home().join(name);

        fs::rename(&file, &aside).unwrap();
        waiting.lets_the_request_on_its_way_arrive();
        waiting.session.server.web_says(r#""allow""#, &question);

        assert_eq!(waiting.requests_within(TIME_AWAY), [""; 0], "{name}");
        assert!(hook.still_runs(), "{name}");
        fs::rename(&aside, &file).unwrap();
        assert_ended_with(ALLOWS, &hook.ended());
    }
}

#[test]
fn the_hook_is_ended() {
    let held_back = answered_after(Duration::from_secs(4), "allow");
    let waiting = SessionAtAQuestion::whose_question_was_taken_before(vec![held_back]);
    let hook = waiting.asks();
    waiting.first_request_for_an_answer();

    let ran = hook.ended_by_the_signal_15();

    assert_eq!(ran.status, None);
    assert_eq!(ran.output, "");
}
