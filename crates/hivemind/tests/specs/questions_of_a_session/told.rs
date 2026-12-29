#![cfg(test)]

use std::thread;
use std::time::Duration;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::companions::ROOM_OF_A_BUSY_COMPUTER;
use crate::server::{Arrival, Reply};
use crate::session::{P, Session};
use crate::session_at_a_question::{
    ALLOWS, SessionAtAQuestion, assert_ended_with, assert_that_it_waits_and_printed_nothing, event,
};
use crate::work::{ANOTHER_WORK, W};

const LONGEST_TIME_TO_THE_TELLING: Duration = Duration::from_secs(5);

fn assert_that_a_question_is_told_soon(waiting: &SessionAtAQuestion) {
    let hook = waiting.asks();
    let longest = LONGEST_TIME_TO_THE_TELLING + ROOM_OF_A_BUSY_COMPUTER;

    let arrivals = waiting.session.server.arrivals_within(longest);

    assert!(
        arrivals.iter().any(Arrival::tells_a_question),
        "{arrivals:#?}"
    );
    assert_that_it_waits_and_printed_nothing(hook);
}

#[test]
fn two_questions_at_once() {
    let waiting = SessionAtAQuestion::new();
    let of_a_subagent = event().replacen('{', r#"{"agent_id":"a3f1","#, 1);

    let first = waiting.asks_for(&of_a_subagent);
    let question = waiting.told_question();
    let second = waiting.asks();
    let another = waiting.told_question();
    waiting.session.server.web_says(r#""allow""#, &another);

    assert_ne!(question, another);
    assert_ended_with(ALLOWS, &second.ended());
    assert_that_it_waits_and_printed_nothing(first);
}

#[test]
fn a_run_waits_for_its_agent() {
    let agent =
        TestAgent::that_starts_a_session_after("echo $$ | tell process\nsleep 20 > /dev/null");
    let waiting = SessionAtAQuestion::of(Session::of_a_server_that_goes_on_after(
        vec![Reply::with_another_work()],
        agent,
    ));
    let run = waiting.session.starts_to_take_work();
    waiting.session.agent.told("process");

    assert_that_a_question_is_told_soon(&waiting);

    let ran = run.ended();
    assert_eq!(ran.output, format!("{ANOTHER_WORK}\n"), "{}", ran.errors());
}

#[test]
fn a_command_or_the_watcher_waits_for_the_answer_to_a_step() {
    thread::scope(|scope| {
        scope.spawn(|| {
            let slow = vec![Reply::taken_after(Duration::from_secs(9))];
            let waiting = SessionAtAQuestion::answered_with(slow);
            let command = waiting.session.starts(&["link", W, P]);
            waiting.session.server.next_arrival();

            assert_that_a_question_is_told_soon(&waiting);

            assert_eq!(command.ended().status, Some(0));
        });
        scope.spawn(|| {
            let slow = vec![Reply::taken_after(Duration::from_secs(9))];
            let waiting = SessionAtAQuestion::answered_with(slow);
            waiting.session.computer.keeps_pull_requests_of(W, 1);
            let watcher = waiting.session.is_watched();
            waiting.session.server.next_arrival();

            assert_that_a_question_is_told_soon(&waiting);

            watcher.killed();
        });
    });
}

#[test]
fn the_taking_is_off() {
    let waiting = SessionAtAQuestion::new();
    waiting
        .session
        .computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false"#);

    assert_that_a_question_is_told_soon(&waiting);
}

#[test]
fn the_session_told_the_end_of_its_work() {
    for end in ["complete", "fail"] {
        let waiting = SessionAtAQuestion::new();
        assert_eq!(waiting.session.ends_with(end).status, Some(0), "{end}");

        assert_that_a_question_is_told_soon(&waiting);
    }
}

#[test]
fn the_session_is_not_known_yet() {
    let waiting = SessionAtAQuestion::new();
    let computer = &waiting.session.computer;
    computer.told_the_start_of(W, State::Starting);

    assert_that_a_question_is_told_soon(&waiting);
}
