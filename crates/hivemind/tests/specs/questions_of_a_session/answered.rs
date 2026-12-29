#![cfg(test)]

use std::fs;

use hivemind::kept_questions::State;

use crate::session_at_a_question::{
    ALLOWS, DENIES, SessionAtAQuestion, assert_ended_with, event, event_of_a_call,
};
use crate::work::{W, id_of};

#[test]
fn the_call_is_allowed_or_denied() {
    for (answer, output, state) in [
        (r#""allow""#, ALLOWS, State::Allowed),
        (r#""deny""#, DENIES, State::Denied),
    ] {
        let waiting = SessionAtAQuestion::new();
        let hook = waiting.asks();
        let question = waiting.told_question();

        waiting.session.server.web_says(answer, &question);

        assert_ended_with(output, &hook.ended());
        let kept = waiting.questions().read(&id_of(&question)).unwrap();
        assert_eq!(kept.state, state);
    }
}

#[test]
fn the_same_call_again() {
    let waiting = SessionAtAQuestion::new();
    let first = waiting.asks();
    let question = waiting.told_question();
    waiting.session.server.web_says(r#""allow""#, &question);
    assert_ended_with(ALLOWS, &first.ended());
    let ran = waiting.call_ran(&event_of_a_call("PostToolUse", &event()));
    assert_eq!(ran.status, Some(0));

    let mut second = waiting.asks();

    let another = waiting.told_question();
    assert_ne!(question, another);
    for _ in 0..2 {
        waiting.next_request_for_the_answer_to(&another);
    }
    assert!(second.still_runs());
    waiting.session.server.web_says(r#""allow""#, &another);
    assert_ended_with(ALLOWS, &second.ended());
}

#[test]
fn what_was_handed_over_cannot_be_written_down() {
    let waiting = SessionAtAQuestion::new();
    let hook = waiting.asks();
    let question = waiting.first_request_for_an_answer();
    let files = waiting.session.computer.folder().join("questions").join(W);
    fs::create_dir(files.join(format!("{question}.json.new"))).unwrap();

    waiting.session.server.web_says(r#""allow""#, &question);

    assert_ended_with(ALLOWS, &hook.ended());
    let kept = waiting.questions().read(&id_of(&question)).unwrap();
    assert_eq!(kept.state, State::Open);
}
