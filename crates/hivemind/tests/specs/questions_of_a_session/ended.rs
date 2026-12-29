#![cfg(test)]

use std::ffi::OsStr;
use std::thread;
use std::time::{Duration, Instant};

use hivemind::event_of_a_hook::Event;
use hivemind::kept_questions::{KeptQuestion, State};
use hivemind::process::Process;
use hivemind::question::Question;

use crate::companions::{OpenSession, ROOM_OF_A_BUSY_COMPUTER};
use crate::runs::Started;
use crate::session_at_a_question::{
    SessionAtAQuestion, answered_after, assert_ended_with,
    assert_that_it_waits_and_printed_nothing, event,
};
use crate::work::{W, id_of};

const LONGEST_TIME_TO_THE_END: Duration = Duration::from_secs(3);
const TIME_FOR_AN_ANSWER_TO_ARRIVE: Duration = Duration::from_millis(300);

fn assert_that_it_ends_soon_without_a_decision(hook: Started) {
    let since = Instant::now();

    let ran = hook.ended();

    let lasted = since.elapsed();
    assert!(
        lasted < LONGEST_TIME_TO_THE_END + ROOM_OF_A_BUSY_COMPUTER,
        "{lasted:?}"
    );
    assert_ended_with("", &ran);
}

fn write_that_the_call_ran_of(question: &str, waiting: &SessionAtAQuestion) {
    let _held_until_it_is_written = waiting.questions().lock_for_a_change().unwrap();
    write_under_the_lock_that_the_call_ran_of(question, waiting);
}

fn write_under_the_lock_that_the_call_ran_of(question: &str, waiting: &SessionAtAQuestion) {
    let questions = waiting.questions();
    let id = id_of(question);
    let kept = questions.read(&id).unwrap();
    let ran = KeptQuestion {
        state: State::Ran,
        ..kept
    };
    questions.write(&id, &ran).unwrap();
}

#[test]
fn the_process_of_the_session_is_killed_and_replaced() {
    let mut waiting = SessionAtAQuestion::new();
    let first = waiting.asks();
    let question = waiting.first_request_for_an_answer();

    waiting.open.is_killed();

    assert_that_it_ends_soon_without_a_decision(first);
    waiting.open = OpenSession::new();
    let second = waiting.asks();
    assert_ne!(waiting.told_question(), question);
    assert_that_it_waits_and_printed_nothing(second);
}

#[test]
fn another_process_has_the_number_of_the_session() {
    let waiting = SessionAtAQuestion::new();
    let that_ended_before = Process {
        began: waiting.open.process.began - 1,
        ..waiting.open.process.clone()
    };
    let event = Event::read_from(event().as_bytes()).unwrap();
    let question =
        Question::in_the_work_called(OsStr::new(W), event, waiting.session.computer.own()).unwrap();
    let since = Instant::now();

    question
        .in_the_session(that_ended_before)
        .put_to_the_web(|decision| panic!("{decision}"))
        .unwrap();

    assert!(since.elapsed() < LONGEST_TIME_TO_THE_END + ROOM_OF_A_BUSY_COMPUTER);
}

#[test]
fn the_file_of_the_question_says_that_its_call_ran() {
    let waiting = SessionAtAQuestion::new();
    let hook = waiting.asks();
    let question = waiting.first_request_for_an_answer();

    write_that_the_call_ran_of(&question, &waiting);

    assert_that_it_ends_soon_without_a_decision(hook);
}

#[test]
fn the_call_ran_while_the_hook_waits_to_hand_an_answer_over() {
    let waiting = SessionAtAQuestion::new();
    let hook = waiting.asks();
    let question = waiting.first_request_for_an_answer();
    let held_by_another = waiting.questions().lock_for_a_change().unwrap();
    waiting.session.server.web_says(r#""allow""#, &question);
    waiting.next_request_for_the_answer_to(&question);
    thread::sleep(TIME_FOR_AN_ANSWER_TO_ARRIVE);

    write_under_the_lock_that_the_call_ran_of(&question, &waiting);
    drop(held_by_another);

    assert_that_it_ends_soon_without_a_decision(hook);
}

#[test]
fn an_answer_that_comes_after_the_call_ran() {
    for pause in [2, 6].map(Duration::from_secs) {
        let held_back = answered_after(pause, "deny");
        let waiting = SessionAtAQuestion::whose_question_was_taken_before(vec![held_back]);
        let hook = waiting.asks();
        let question = waiting.first_request_for_an_answer();

        write_that_the_call_ran_of(&question, &waiting);

        assert_that_it_ends_soon_without_a_decision(hook);
    }
}
