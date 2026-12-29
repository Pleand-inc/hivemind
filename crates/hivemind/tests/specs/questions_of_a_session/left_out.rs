#![cfg(test)]

use std::time::Duration;

use crate::computer::address_with;
use crate::processes::LONGEST_WAIT;
use crate::server::{Replies, Reply, heartbeat_of};
use crate::session_at_a_question::{
    ALLOWS, LONGER_THAN_SOME_REQUESTS, SessionAtAQuestion, answered_after, assert_ended_with,
    assert_that_it_waits_and_printed_nothing, body_with_the_identifier_alone, event_with,
    question_in,
};
use crate::work::W;

const TURNS_THE_ANSWERS_ON: &str = r#"{"work":null,"answer":"allow","answers":true}"#;
const TIME_TO_TURN_THE_ANSWERS_OFF: &str = "4";

fn that_would_turn_the_answers_on() -> Reply {
    Reply::with_retry_after("1", 200, TURNS_THE_ANSWERS_ON)
}

#[test]
fn the_answers_are_off() {
    for (from, to) in [
        (r#""answers":true"#, r#""answers":false"#),
        (r#","answers":true"#, ""),
    ] {
        let waiting = SessionAtAQuestion::answered_with(Replies {
            to_heartbeats: vec![that_would_turn_the_answers_on()],
            to_others: vec![that_would_turn_the_answers_on(); 3],
        });
        let session = &waiting.session;
        session.computer.replace_in_the_settings(from, to);
        let watcher = session.is_watched();
        session
            .server
            .arrivals_until(&heartbeat_of(W), LONGEST_WAIT);
        assert_eq!(session.takes_work().status, Some(0));
        assert_eq!(session.links(&address_with(1)).status, Some(0));

        let hook = waiting.asks();
        let telling = waiting.next_telling();

        assert_eq!(
            telling,
            body_with_the_identifier_alone(&question_in(&telling))
        );
        let mut after_it = waiting.requests_within(Duration::from_secs(15));
        after_it.retain(|said| *said != heartbeat_of(W));
        assert_eq!(after_it, [""; 0]);
        watcher.killed();
        assert_that_it_waits_and_printed_nothing(hook);
    }
}

#[test]
fn the_answers_are_turned_off_while_a_question_is_open() {
    let waiting = SessionAtAQuestion::new();
    let mut hook = waiting.asks();
    let question = waiting.first_request_for_an_answer();

    waiting.turns_the_answers_off();
    waiting.lets_the_request_on_its_way_arrive();
    waiting.session.server.web_says(r#""allow""#, &question);
    let while_they_are_off = waiting.requests_within(Duration::from_secs(10));
    assert_eq!(while_they_are_off, [""; 0]);
    assert!(hook.still_runs());

    waiting.turns_the_answers_on();
    assert_ended_with(ALLOWS, &hook.ended());
}

#[test]
fn the_answers_are_turned_off_while_an_answer_is_on_its_way() {
    let waiting = SessionAtAQuestion::whose_question_was_taken_before(vec![answered_after(
        Duration::from_secs(4),
        "allow",
    )]);
    let hook = waiting.asks();
    waiting.first_request_for_an_answer();

    waiting.turns_the_answers_off();

    let after_the_answer = waiting.requests_within(Duration::from_secs(8));
    assert_eq!(after_the_answer, [""; 0]);
    assert_that_it_waits_and_printed_nothing(hook);
}

#[test]
fn the_answers_are_turned_off_before_the_server_took_a_question() {
    let failed = Reply::with_retry_after(TIME_TO_TURN_THE_ANSWERS_OFF, 500, "");
    let waiting = SessionAtAQuestion::answered_with(vec![failed]);
    let hook = waiting.asks();
    let with_what_it_asks = waiting.next_telling();
    assert!(with_what_it_asks.contains("uname"), "{with_what_it_asks}");

    waiting.turns_the_answers_off();

    let question = question_in(&with_what_it_asks);
    assert_eq!(
        waiting.next_telling(),
        body_with_the_identifier_alone(&question)
    );
    waiting.turns_the_answers_on();
    let after_it_was_taken = waiting.requests_within(LONGER_THAN_SOME_REQUESTS);
    assert_eq!(after_it_was_taken, [""; 0]);
    assert_that_it_waits_and_printed_nothing(hook);
}

#[test]
fn the_answers_are_turned_on_while_a_question_is_open() {
    let waiting = SessionAtAQuestion::new();
    waiting.turns_the_answers_off();
    let hook = waiting.asks();
    waiting.told_question();

    waiting.turns_the_answers_on();

    let after_it_was_taken = waiting.requests_within(LONGER_THAN_SOME_REQUESTS);
    assert_eq!(after_it_was_taken, [""; 0]);
    let next = waiting.asks();
    let telling = waiting.next_telling();
    assert!(telling.contains("uname"), "{telling}");
    for hook in [hook, next] {
        assert_that_it_waits_and_printed_nothing(hook);
    }
}

#[test]
fn a_choice_and_a_plan() {
    for tool in ["AskUserQuestion", "ExitPlanMode"] {
        let waiting = SessionAtAQuestion::answered_with(vec![that_would_turn_the_answers_on()]);

        let hook = waiting.asks_for(&event_with(tool, r#"{"plan":"Move the button"}"#));

        let telling = waiting.next_telling();
        assert_eq!(
            telling,
            body_with_the_identifier_alone(&question_in(&telling)),
            "{tool}"
        );
        let after_it = waiting.requests_within(LONGER_THAN_SOME_REQUESTS);
        assert_eq!(after_it, [""; 0], "{tool}");
        assert_that_it_waits_and_printed_nothing(hook);
    }
}
