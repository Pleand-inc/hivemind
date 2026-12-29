#![cfg(test)]

use std::thread;
use std::time::Duration;

use crate::companions::{Accompanied, ROOM_OF_A_BUSY_COMPUTER, within_a_pause_of};
use crate::processes::LONGEST_WAIT;
use crate::quick_watcher::{said_beside_heartbeats_in, seconds};
use crate::runs::Started;
use crate::server::{Reply, told_the_end_of_the_question};
use crate::session_at_a_question::{
    ALLOWS, DENIES, SessionAtAQuestion, assert_ended_with,
    assert_that_it_ends_soon_without_a_decision,
};

struct WatchedQuestion {
    waiting: SessionAtAQuestion,
    question: String,
    hook: Started,
    _watcher: Started,
}

impl WatchedQuestion {
    fn of(waiting: SessionAtAQuestion) -> Self {
        Self {
            _watcher: waiting.session.is_watched(),
            hook: waiting.asks(),
            question: waiting.told_question(),
            waiting,
        }
    }

    fn whose_end_gets(replies: Vec<Reply>) -> Self {
        let watched = Self::of(SessionAtAQuestion::new());
        watched
            .waiting
            .session
            .server
            .answers_the_ends_of(&watched.question, replies);
        watched
    }

    fn end_that_says(&self, answer: &str) -> String {
        told_the_end_of_the_question(&self.question, answer)
    }

    fn web_says(&self, answer: &str) {
        self.waiting.session.server.web_says(answer, &self.question);
    }
}

#[test]
fn an_answer_of_the_web() {
    for (answer, output) in [(r#""allow""#, ALLOWS), (r#""deny""#, DENIES)] {
        let watched = WatchedQuestion::of(SessionAtAQuestion::new());

        watched.web_says(answer);

        let end = watched.end_that_says(answer);
        assert_ended_with(output, &watched.hook.ended());
        assert_eq!(watched.waiting.ends_within(seconds(75)), [end]);
    }
}

#[test]
fn a_no_at_the_terminal() {
    let watched = WatchedQuestion::of(SessionAtAQuestion::new());

    watched.hook.ended_by_the_signal_15();

    watched.waiting.end_arrives_soon(&watched.question, "null");
}

#[test]
fn the_server_has_the_end() {
    thread::scope(|scope| {
        for status in [204, 400, 404, 409] {
            scope.spawn(move || {
                let watched = WatchedQuestion::whose_end_gets(vec![Reply::of(status, "")]);
                let end = watched.end_that_says("null");

                watched.hook.killed();

                assert_eq!(watched.waiting.ends_within(seconds(80)), [end], "{status}");
            });
        }
    });
}

#[test]
fn an_answer_to_an_end_that_holds_more() {
    let holds_more = Reply::with_retry_after("3600", 200, r#"{"answer":null,"again":true}"#);
    let watched = WatchedQuestion::whose_end_gets(vec![holds_more]);
    watched.waiting.session.computer.allows_at_work(3);
    let _open = Accompanied::quickly_on(&watched.waiting.session.computer);
    watched.waiting.session.next_question();
    let end = watched.end_that_says("null");

    watched.hook.killed();

    let server = &watched.waiting.session.server;
    let mut arrivals =
        server.arrivals_until(&end, Duration::from_secs(5) + ROOM_OF_A_BUSY_COMPUTER);
    let told = arrivals.pop().unwrap();
    for _ in 0..2 {
        let round = watched.waiting.session.next_question();
        let gone = round.at - told.at;
        assert!(gone < 2 * within_a_pause_of(30).end, "{gone:?}");
    }
    assert_eq!(watched.waiting.ends_within(seconds(75)), [""; 0]);
}

#[test]
fn the_server_fails_at_an_end() {
    thread::scope(|scope| {
        for reply in [Reply::of(500, ""), Reply::closed()] {
            scope.spawn(move || {
                let watched = WatchedQuestion::whose_end_gets(vec![reply]);
                let end = watched.end_that_says("null");
                watched.hook.killed();
                watched.waiting.end_arrives_soon(&watched.question, "null");

                let ends = watched
                    .waiting
                    .ends_within(seconds(90) + ROOM_OF_A_BUSY_COMPUTER);

                assert_eq!(ends, [end]);
            });
        }
    });
}

#[test]
fn a_question_that_was_never_taken() {
    let waiting = SessionAtAQuestion::answered_with(vec![Reply::silence()]);
    let watched = WatchedQuestion::of(waiting);
    let end = watched.end_that_says("null");

    watched.hook.ended_by_the_signal_15();

    let arrivals = watched
        .waiting
        .session
        .server
        .arrivals_within(Duration::from_secs(15));
    assert_eq!(said_beside_heartbeats_in(&arrivals), [end]);
}

#[test]
fn a_question_that_was_taken() {
    let watched = WatchedQuestion::of(SessionAtAQuestion::new());
    watched
        .waiting
        .next_request_for_the_answer_to(&watched.question);

    watched.hook.ended_by_the_signal_15();

    watched.waiting.end_arrives_soon(&watched.question, "null");
    let later = watched
        .waiting
        .session
        .server
        .arrivals_within(Duration::from_secs(15));
    assert_eq!(said_beside_heartbeats_in(&later), [""; 0]);
}

#[test]
fn a_yes_at_the_terminal_and_then_a_no_on_the_web() {
    let watched = WatchedQuestion::of(SessionAtAQuestion::new());
    let taken_back = watched.end_that_says("null");
    watched.web_says(r#""deny""#);
    assert_ended_with(DENIES, &watched.hook.ended());
    watched
        .waiting
        .end_arrives_soon(&watched.question, r#""deny""#);

    watched.waiting.equal_call_ran("toolu_01");

    assert_eq!(watched.waiting.ends_within(seconds(75)), [taken_back]);
}

#[test]
fn the_first_end_was_not_taken() {
    let watched = WatchedQuestion::whose_end_gets(vec![Reply::closed()]);
    let taken_back = watched.end_that_says("null");
    watched.web_says(r#""deny""#);
    assert_ended_with(DENIES, &watched.hook.ended());
    watched
        .waiting
        .end_arrives_soon(&watched.question, r#""deny""#);

    watched.waiting.equal_call_ran("toolu_01");

    let ends = watched.waiting.ends_within(seconds(150));
    assert_eq!(ends, [taken_back]);
}

#[test]
fn a_question_that_the_server_ends_or_refuses() {
    thread::scope(|scope| {
        for status in [409, 404] {
            scope.spawn(move || {
                let watched = WatchedQuestion::of(SessionAtAQuestion::new());
                watched.waiting.session.server.answers_each_question_about(
                    &watched.question,
                    Reply::of(status, r#"{"answer":"allow"}"#),
                );

                assert_that_it_ends_soon_without_a_decision(watched.hook);

                watched.waiting.end_arrives_soon(&watched.question, "null");
            });
        }
        for status in [409, 404, 400] {
            scope.spawn(move || {
                let refusal = Reply::of(status, r#"{"answer":"allow"}"#);
                let waiting = SessionAtAQuestion::answered_with(vec![refusal]);
                let watched = WatchedQuestion::of(waiting);

                assert_that_it_ends_soon_without_a_decision(watched.hook);

                let arrivals = watched
                    .waiting
                    .session
                    .server
                    .arrivals_until_the_end_of_a_question(LONGEST_WAIT);
                assert_eq!(
                    said_beside_heartbeats_in(&arrivals),
                    [told_the_end_of_the_question(&watched.question, "null")],
                    "{status}"
                );
            });
        }
    });
}
