#![cfg(test)]

use crate::server::{Reply, asked_for_the_answer_to};
use crate::session_at_a_question::{
    ALLOWS, DENIES, SessionAtAQuestion, assert_ended_with, question_in,
};

const ALLOWED: &str = r#"{"answer":"allow"}"#;
const MOST_BYTES_OF_AN_ANSWER: usize = 1_000_000;

fn assert_that_none_of_them_is_an_answer(replies: Vec<Reply>) {
    let count = replies.len();
    let waiting = SessionAtAQuestion::whose_question_was_taken_before(replies);
    let mut hook = waiting.asks();
    let question = waiting.told_question();

    for _ in 0..=count {
        assert_eq!(
            waiting.session.server.next_arrival(),
            asked_for_the_answer_to(&question)
        );
    }

    assert!(hook.still_runs());
    waiting.session.server.web_says(r#""allow""#, &question);
    assert_ended_with(ALLOWS, &hook.ended());
}

fn assert_that_each_is_asked_for_once(replies: Vec<Reply>, output: &str) {
    let count = replies.len();
    let waiting = SessionAtAQuestion::whose_question_was_taken_before(replies);

    let ran = waiting.asks().ended();

    assert_ended_with(output, &ran);
    let said = waiting.session.server.seen().said();
    let (telling, asking) = said.split_first().unwrap();
    let asked = asked_for_the_answer_to(&question_in(telling));
    assert_eq!(asking, vec![asked; count]);
}

#[test]
fn somebody_allows_the_call() {
    assert_that_each_is_asked_for_once(
        vec![
            Reply::with_the_answer("null"),
            Reply::with_the_answer(r#""allow","by":"ada""#),
        ],
        ALLOWS,
    );
}

#[test]
fn somebody_denies_the_call() {
    assert_that_each_is_asked_for_once(vec![Reply::with_the_answer(r#""deny""#)], DENIES);
}

#[test]
fn the_work_was_lost_while_the_question_was_open() {
    for status in [409, 404] {
        assert_that_each_is_asked_for_once(vec![Reply::with_retry_after("1", status, ALLOWED)], "");
    }
}

#[test]
fn an_answer_that_breaks_off() {
    let head = "HTTP/1.1 200 OK\r\nRetry-After: 1\r\nContent-Length: 40\r\n\r\n";
    let broken = format!("{head}{ALLOWED}");

    assert_that_none_of_them_is_an_answer(vec![Reply::whole(broken.into_bytes())]);
}

#[test]
fn another_body() {
    let too_large = format!(
        "{ALLOWED}{}",
        " ".repeat(MOST_BYTES_OF_AN_ANSWER + 1 - ALLOWED.len())
    );
    let bodies = [
        "",
        "{",
        "[]",
        r#""allow""#,
        r#"["allow"]"#,
        "{}",
        r#"{"answer":"ALLOW"}"#,
        r#"{"answer":"always"}"#,
        r#"{"answer":true}"#,
        r#"{"answer":["allow"]}"#,
        &too_large,
    ];

    assert_that_none_of_them_is_an_answer(
        bodies
            .iter()
            .map(|body| Reply::with_retry_after("1", 200, body))
            .collect(),
    );
}

#[test]
fn another_status_of_an_answer() {
    let mut replies: Vec<_> = [201, 302, 401, 500]
        .iter()
        .map(|status| Reply::with_retry_after("1", *status, ALLOWED))
        .collect();
    replies.push(Reply::silence());

    assert_that_none_of_them_is_an_answer(replies);
}
