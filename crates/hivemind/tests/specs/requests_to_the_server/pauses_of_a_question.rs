#![cfg(test)]

use std::ops::Range;
use std::time::Duration;

use hivemind::question::pause_after;
use hivemind::requests::seconds_in;

use crate::companions::{Accompanied, ROOM_OF_A_BUSY_COMPUTER};
use crate::processes::LONGEST_WAIT;
use crate::server::{ASKED_FOR_A_WORK, Arrival, Reply, asked_for_the_answer_to};
use crate::session_at_a_question::{SessionAtAQuestion, assert_that_it_waits_and_printed_nothing};

const NOT_ANSWERED: &str = r#"{"answer":null}"#;
const LONGEST_WAY_OF_A_REQUEST: Duration = Duration::from_millis(200);

fn from_to(first: u64, last: u64) -> Range<Duration> {
    Duration::from_secs(first).saturating_sub(LONGEST_WAY_OF_A_REQUEST)
        ..Duration::from_secs(last) + ROOM_OF_A_BUSY_COMPUTER
}

fn assert_that_the_requests_come_after(pauses: &[Range<Duration>], replies: Vec<Reply>) {
    let waiting = SessionAtAQuestion::answered_with(replies);
    let hook = waiting.asks();
    let mut before = waiting.session.server.next();
    for pause in pauses {
        let next = waiting.session.server.next();
        let gone = next.at - before.at;
        assert!(pause.contains(&gone), "{gone:?} and not {pause:?}");
        before = next;
    }
    assert_that_it_waits_and_printed_nothing(hook);
}

#[test]
fn no_header() {
    assert_that_the_requests_come_after(
        &[from_to(5, 7), from_to(5, 7), from_to(5, 7)],
        vec![
            Reply::taken(),
            Reply::of(200, NOT_ANSWERED),
            Reply::of(200, NOT_ANSWERED),
        ],
    );
}

#[test]
fn a_request_without_an_answer() {
    assert_that_the_requests_come_after(
        &[from_to(1, 3), from_to(15, 18)],
        vec![Reply::that_has_the_question(), Reply::silence()],
    );
}

#[test]
fn a_longer_and_a_shorter_time() {
    assert_that_the_requests_come_after(
        &[from_to(1, 3), from_to(12, 14), from_to(1, 3)],
        vec![
            Reply::that_has_the_question(),
            Reply::with_retry_after("12", 200, NOT_ANSWERED),
            Reply::with_the_answer("null"),
        ],
    );
    assert_that_the_requests_come_after(
        &[from_to(12, 14)],
        vec![Reply::with_retry_after("12", 503, "")],
    );
}

#[test]
fn the_bounds_and_other_forms_of_a_pause() {
    for (retry_after, pause) in [
        ("0", 1),
        ("3600", 3_600),
        ("3601", 3_600),
        ("-5", 5),
        ("1.5", 5),
        ("Fri, 31 Dec 2027 23:59:59 GMT", 5),
    ] {
        let named = seconds_in(&retry_after.parse().unwrap());
        assert_eq!(
            pause_after(named),
            Duration::from_secs(pause),
            "{retry_after}"
        );
    }
}

#[test]
fn two_questions_and_an_open_session() {
    let waiting = SessionAtAQuestion::new();
    let server = &waiting.session.server;
    waiting.session.computer.allows_at_work(3);
    let first = waiting.asks();
    let held_back = waiting.told_question();
    server.answers_each_question_about(
        &held_back,
        Reply::with_retry_after("600", 200, NOT_ANSWERED),
    );
    waiting.next_request_for_the_answer_to(&held_back);
    waiting.lets_the_request_on_its_way_arrive();
    let second = waiting.asks();
    let another = waiting.told_question();

    let _open = Accompanied::on(&waiting.session.computer);

    let mut arrivals = server.arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    let asked = arrivals.last().unwrap().at;
    arrivals.extend(server.arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT));
    let gone = arrivals.last().unwrap().at - asked;
    assert!(from_to(30, 43).contains(&gone), "{gone:?}");
    let count_of_the_requests_about = |question: &str| {
        let said = asked_for_the_answer_to(question);
        let is_about_it = |arrival: &&Arrival| arrival.said == said;
        arrivals.iter().filter(is_about_it).count()
    };
    assert_eq!(count_of_the_requests_about(&held_back), 0);
    assert!(count_of_the_requests_about(&another) >= 10);
    let _watcher = waiting.session.is_watched();
    assert_that_it_waits_and_printed_nothing(first);
    waiting.end_arrives_soon(&held_back, "null");
    assert_that_it_waits_and_printed_nothing(second);
}
