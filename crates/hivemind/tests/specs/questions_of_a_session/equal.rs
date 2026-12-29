#![cfg(test)]

use std::io::Write;
use std::process::Stdio;
use std::thread;
use std::time::Duration;

use crate::quick_watcher::seconds;
use crate::runs::Started;
use crate::server::{Reply, told_the_end_of_the_question};
use crate::session_at_a_question::{
    ALLOWS, DENIES, SessionAtAQuestion, assert_ended_with,
    assert_that_it_ends_soon_without_a_decision, assert_that_they_run_5_seconds_later, event,
    event_of_a_call,
};
use crate::work::W;

const LONGEST_START_OF_A_HOOK: Duration = Duration::from_secs(3);

struct EqualQuestions {
    waiting: SessionAtAQuestion,
    first: Started,
    second: Started,
    first_question: String,
    second_question: String,
}

impl EqualQuestions {
    fn new() -> Self {
        let waiting = SessionAtAQuestion::new();
        let first = waiting.asks();
        let first_question = waiting.told_question();
        let second = waiting.asks();
        let second_question = waiting.told_question();
        Self {
            waiting,
            first,
            second,
            first_question,
            second_question,
        }
    }

    fn web_says_to_the_first(&self, answer: &str) {
        self.waiting
            .session
            .server
            .web_says(answer, &self.first_question);
    }

    fn web_says_to_the_second(&self, answer: &str) {
        self.waiting
            .session
            .server
            .web_says(answer, &self.second_question);
    }
}

#[test]
fn one_is_allowed_on_the_web() {
    let mut equal = EqualQuestions::new();
    equal.web_says_to_the_first(r#""allow""#);
    assert_ended_with(ALLOWS, &equal.first.ended());

    equal.waiting.equal_call_ran("toolu_01");

    assert_that_they_run_5_seconds_later([&mut equal.second]);
    equal.waiting.equal_call_ran("toolu_02");
    assert_that_it_ends_soon_without_a_decision(equal.second);
}

#[test]
fn one_is_answered_at_the_terminal() {
    let mut equal = EqualQuestions::new();

    equal.waiting.equal_call_ran("toolu_01");

    assert_that_they_run_5_seconds_later([&mut equal.first, &mut equal.second]);
    equal.waiting.equal_call_ran("toolu_02");
    assert_that_it_ends_soon_without_a_decision(equal.first);
    assert_that_it_ends_soon_without_a_decision(equal.second);
}

#[test]
fn the_web_answers_both_after_one_call_ran() {
    let equal = EqualQuestions::new();
    equal.waiting.equal_call_ran("toolu_01");

    equal.web_says_to_the_first(r#""allow""#);
    equal.web_says_to_the_second(r#""deny""#);

    assert_ended_with(ALLOWS, &equal.first.ended());
    assert_ended_with(DENIES, &equal.second.ended());
}

#[test]
fn one_is_allowed_after_a_call_ran() {
    let mut equal = EqualQuestions::new();
    equal.waiting.equal_call_ran("toolu_01");
    equal.web_says_to_the_first(r#""allow""#);
    assert_ended_with(ALLOWS, &equal.first.ended());
    assert_that_they_run_5_seconds_later([&mut equal.second]);

    equal.waiting.equal_call_ran("toolu_02");

    assert_that_it_ends_soon_without_a_decision(equal.second);
}

#[test]
fn a_call_that_went_with_an_answer_counts_for_no_other_question() {
    let mut equal = EqualQuestions::new();
    equal.waiting.equal_call_ran("toolu_01");
    equal.web_says_to_the_first(r#""allow""#);
    assert_ended_with(ALLOWS, &equal.first.ended());
    let mut third = equal.waiting.asks();
    equal.waiting.told_question();

    equal.waiting.equal_call_ran("toolu_02");

    assert_that_they_run_5_seconds_later([&mut equal.second, &mut third]);
}

#[test]
fn one_is_denied() {
    let equal = EqualQuestions::new();
    let _watcher = equal.waiting.session.is_watched();
    equal.web_says_to_the_first(r#""deny""#);
    assert_ended_with(DENIES, &equal.first.ended());
    equal
        .waiting
        .end_arrives_soon(&equal.first_question, r#""deny""#);

    equal.waiting.equal_call_ran("toolu_01");

    assert_that_it_ends_soon_without_a_decision(equal.second);
    assert_eq!(
        equal.waiting.ends_within(seconds(75)),
        [told_the_end_of_the_question(&equal.second_question, "null")]
    );
}

#[test]
fn one_is_denied_after_a_call_ran() {
    let mut equal = EqualQuestions::new();
    let _watcher = equal.waiting.session.is_watched();
    equal.waiting.equal_call_ran("toolu_01");

    equal.web_says_to_the_first(r#""deny""#);

    assert_ended_with(DENIES, &equal.first.ended());
    let ends = equal.waiting.ends_within(Duration::from_secs(5));
    let last = told_the_end_of_the_question(&equal.first_question, "null");
    assert_eq!(ends.last(), Some(&last), "{ends:#?}");
    assert!(equal.second.still_runs());
    equal.waiting.equal_call_ran("toolu_02");
    assert_that_it_ends_soon_without_a_decision(equal.second);
}

#[test]
fn one_after_the_other() {
    let waiting = SessionAtAQuestion::new();
    let first = waiting.asks();
    waiting.told_question();
    waiting.equal_call_ran("toolu_01");
    assert_that_it_ends_soon_without_a_decision(first);

    let mut second = waiting.asks();

    waiting.told_question();
    assert_that_they_run_5_seconds_later([&mut second]);
    waiting.equal_call_ran("toolu_02");
    assert_that_it_ends_soon_without_a_decision(second);
}

fn after_the_signal_9(equal: EqualQuestions) -> (SessionAtAQuestion, Started, String) {
    equal.first.killed();
    (equal.waiting, equal.second, equal.second_question)
}

fn after_the_status_409(equal: EqualQuestions) -> (SessionAtAQuestion, Started, String) {
    equal
        .waiting
        .session
        .server
        .answers_each_question_about(&equal.first_question, Reply::of(409, ""));
    assert_ended_with("", &equal.first.ended());
    (equal.waiting, equal.second, equal.second_question)
}

#[test]
fn the_hook_of_one_ended() {
    thread::scope(|scope| {
        for end_the_first in [after_the_signal_9, after_the_status_409] {
            scope.spawn(move || {
                let (waiting, mut second, question) = end_the_first(EqualQuestions::new());

                waiting.equal_call_ran("toolu_01");

                assert_that_they_run_5_seconds_later([&mut second]);
                waiting.session.server.web_says(r#""allow""#, &question);
                assert_ended_with(ALLOWS, &second.ended());
            });
        }
    });
}

#[test]
fn the_hook_of_one_ended_and_both_calls_ran() {
    let (waiting, mut second, _) = after_the_signal_9(EqualQuestions::new());
    waiting.equal_call_ran("toolu_01");
    assert_that_they_run_5_seconds_later([&mut second]);

    waiting.equal_call_ran("toolu_02");

    assert_that_it_ends_soon_without_a_decision(second);
}

#[test]
fn a_call_after_the_hook_of_its_question_ended() {
    let waiting = SessionAtAQuestion::new();
    let first = waiting.asks();
    waiting.told_question();
    first.killed();
    waiting.equal_call_ran("toolu_01");
    let second = waiting.asks();
    waiting.told_question();

    waiting.equal_call_ran("toolu_02");

    assert_that_it_ends_soon_without_a_decision(second);
}

#[test]
fn a_call_that_is_told_twice_counts_once() {
    let mut equal = EqualQuestions::new();
    equal.web_says_to_the_first(r#""allow""#);
    assert_ended_with(ALLOWS, &equal.first.ended());

    equal.waiting.equal_call_ran("toolu_01");
    equal.waiting.equal_call_ran("toolu_01");

    assert_that_they_run_5_seconds_later([&mut equal.second]);
}

#[test]
fn a_question_that_was_asked_after_the_call_ran() {
    let waiting = SessionAtAQuestion::new();
    let mut settling = waiting
        .hook_that_runs(["settle", W])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    thread::sleep(LONGEST_START_OF_A_HOOK);
    let mut hook = waiting.asks();
    waiting.told_question();

    let mut input = settling.stdin.take().unwrap();
    let call = event_of_a_call("PostToolUse", &event());
    input.write_all(call.as_bytes()).unwrap();
    drop(input);

    assert_eq!(settling.wait().unwrap().code(), Some(0));
    assert_that_they_run_5_seconds_later([&mut hook]);
    waiting.equal_call_ran("toolu_02");
    assert_that_it_ends_soon_without_a_decision(hook);
}
