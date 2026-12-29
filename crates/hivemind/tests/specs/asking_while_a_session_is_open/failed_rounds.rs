#![cfg(test)]

use std::fs;
use std::thread;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::server::{ASKED_FOR_A_WORK, Reply};
use crate::session::{Session, answered_with};
use crate::taking_work::records::put_a_link_to_nothing_in_the_place_of_the_records_of;
use crate::timed_rounds::TimedRounds;
use crate::work::{
    ANOTHER_WORK, ANSWER_WITH_W, ANSWER_WITHOUT_A_WORK, KEY, W, answer_with_the_work,
    answer_with_w_held_for,
};

const SOON: &str = "1";

struct Case {
    called: &'static str,
    session: fn() -> Session,
}

fn given_w_with_an_agent_that_runs(script: &str) -> Session {
    Session::of_a_server_that_goes_on_after(vec![Reply::with_w()], TestAgent::that_runs(script))
}

fn answered(replies: Vec<Reply>) -> Session {
    Session::of_a_server_that_goes_on_after(replies, TestAgent::that_starts_a_session())
}

fn with_a_step_that_waits(replies: Vec<Reply>) -> Session {
    let session = answered(replies);
    session.computer.kept_pull_requests_of(W, 1);
    session
}

const THAT_FAIL: [Case; 12] = [
    Case {
        called: "500 for a step",
        session: || with_a_step_that_waits(answered_with(&[500])),
    },
    Case {
        called: "no answer to a step",
        session: || with_a_step_that_waits(vec![Reply::silence()]),
    },
    Case {
        called: "an answer to a step that cannot be written down",
        session: || {
            let session = with_a_step_that_waits(answered_with(&[204]));
            session.computer.cannot_write_the_record_of(W);
            session
        },
    },
    Case {
        called: "no connection",
        session: Session::that_reaches_no_server,
    },
    Case {
        called: "no answer to the question",
        session: || answered(vec![Reply::silence()]),
    },
    Case {
        called: "401",
        session: || answered(answered_with(&[401])),
    },
    Case {
        called: "a body that is no JSON",
        session: || answered(vec![Reply::of(200, "{")]),
    },
    Case {
        called: "a record that cannot be written",
        session: || {
            let session = answered(vec![Reply::with_w()]);
            put_a_link_to_nothing_in_the_place_of_the_records_of(&session.computer);
            session
        },
    },
    Case {
        called: "a hold that is too short",
        session: || answered(vec![Reply::of(200, &answer_with_w_held_for(29))]),
    },
    Case {
        called: "an agent that does not exist",
        session: || {
            let session = answered(vec![Reply::with_w()]);
            session
                .computer
                .replace_in_the_settings("/agent\"]", "/no-agent\"]");
            session
        },
    },
    Case {
        called: "an agent that ends with 1",
        session: || given_w_with_an_agent_that_runs("exit 1"),
    },
    Case {
        called: "an agent that does not end",
        session: || given_w_with_an_agent_that_runs("exec sleep 40"),
    },
];

const THAT_DO_NOT_FAIL: [Case; 3] = [
    Case {
        called: "404 for a step",
        session: || with_a_step_that_waits(answered_with(&[404])),
    },
    Case {
        called: "409 for a step",
        session: || with_a_step_that_waits(answered_with(&[409])),
    },
    Case {
        called: "a work that was started before",
        session: || {
            let session = answered(vec![Reply::with_w()]);
            session.computer.told_the_start_of(W, State::Started);
            session
        },
    },
];

fn assert_that_each_is_followed_by_a_pause_of(pause: u64, cases: &[Case]) {
    thread::scope(|scope| {
        for case in cases {
            scope.spawn(move || {
                let rounds = TimedRounds::of((case.session)());
                println!("{}", case.called);
                rounds.assert_that_rounds_are_followed_by_pauses_of(&[pause]);
            });
        }
    });
}

#[test]
fn six_rounds_fail() {
    let rounds = TimedRounds::of(answered(answered_with(&[500; 6])));

    rounds.assert_that_rounds_are_followed_by_pauses_of(&[60, 120, 240, 300, 300, 300, 30]);

    assert_eq!(
        rounds.session.server.arrivals_since_the_last_look(),
        [ASKED_FOR_A_WORK; 7]
    );
}

#[test]
fn what_counts_as_failed() {
    assert_that_each_is_followed_by_a_pause_of(60, &THAT_FAIL);
}

#[test]
fn what_does_not_count_as_failed() {
    assert_that_each_is_followed_by_a_pause_of(30, &THAT_DO_NOT_FAIL);
}

#[test]
fn a_round_without_a_key_does_not_count_as_failed() {
    let rounds = TimedRounds::of(answered(Vec::new()));
    let computer = &rounds.session.computer;
    fs::remove_file(computer.key_file()).unwrap();
    assert!(rounds.makes_a_round_at(0));

    assert!(computer.set_key(KEY.as_bytes()).status.success());

    assert!(!rounds.makes_a_round_at(29));
    assert_eq!(
        rounds.session.server.arrivals_since_the_last_look(),
        [""; 0]
    );
    assert!(rounds.makes_a_round_at(30));
    assert_eq!(
        rounds.session.server.arrivals_since_the_last_look(),
        [ASKED_FOR_A_WORK]
    );
}

#[test]
fn the_agent_fails_and_the_server_wants_to_be_asked_soon() {
    let soon = |status, body: &str| Reply::with_retry_after(SOON, status, body);
    let session = Session::of_a_server_that_goes_on_after(
        vec![
            soon(200, ANSWER_WITH_W),
            soon(204, ""),
            soon(200, &answer_with_the_work(ANOTHER_WORK)),
            soon(204, ""),
            soon(200, ANSWER_WITHOUT_A_WORK),
        ],
        TestAgent::that_runs("exit 1"),
    );

    TimedRounds::of(session).assert_that_rounds_are_followed_by_pauses_of(&[60, 120, 1]);
}

#[test]
fn no_record_can_be_written_and_the_server_wants_to_be_asked_soon() {
    let session = answered(vec![Reply::with_retry_after(SOON, 200, ANSWER_WITH_W); 2]);
    put_a_link_to_nothing_in_the_place_of_the_records_of(&session.computer);

    TimedRounds::of(session).assert_that_rounds_are_followed_by_pauses_of(&[60, 120]);
}

#[test]
fn the_agent_fails_and_the_server_wants_to_be_asked_late() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::with_w(), Reply::with_retry_after("600", 204, "")],
        TestAgent::that_runs("exit 1"),
    );

    TimedRounds::of(session).assert_that_rounds_are_followed_by_pauses_of(&[600]);
}
