#![cfg(test)]

use std::fs::File;
use std::thread;
use std::time::{Duration, SystemTime};

use hivemind::record::State;
use hivemind::requests::{Reason, SessionStep};

use crate::agent::TestAgent;
use crate::companions::{Accompanied, ROOM_OF_A_BUSY_COMPUTER, within_a_pause_of};
use crate::processes::{LONGEST_WAIT, kill};
use crate::quick_watcher::{said_beside_heartbeats_in, seconds};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, told_a_session_of, told_as_completed, told_the_end_of_the_session_of,
};
use crate::session::{Session, answered_with, assert_taken};
use crate::timed_rounds::TimedRounds;
use crate::work::{ANOTHER_WORK, THIRD_WORK, W};

const SEVEN_DAYS: Duration = Duration::from_hours(168);

fn assert_that_nothing_is_asked_for_within(time: Duration, session: &Session) {
    let arrivals = session.server.arrivals_within(time);
    assert_eq!(said_beside_heartbeats_in(&arrivals), [""; 0]);
}

fn assert_started_after_the_pause(work: &str, session: &Session) {
    let limit = within_a_pause_of(30).end;
    session
        .server
        .arrivals_until(&told_a_session_of(work), limit);
}

pub fn has_a_session_at_work_that_is_watched(work: &str, session: &Session) -> File {
    session
        .computer
        .holds_a_session_of(work, session.agent.leaves_a_session());
    session.computer.holds_the_lock_of_the_watcher_of(work)
}

fn holds_a_step_that_waits(work: &str, session: &Session) {
    session.computer.told_the_start_of(work, State::Started);
    session.computer.change_the_record_of(work, |record| {
        record.steps.keep(&SessionStep::WorkCompleted);
    });
}

fn assert_that_the_next_work_waits_for(end: &str) {
    let session = Session::that_waits_for_a_work();
    session.server.gets(Reply::with_w());
    let _open = Accompanied::quickly_on(&session.computer);
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    session.server.gets(Reply::with_another_work());
    assert_that_nothing_is_asked_for_within(seconds(90), &session);

    assert_taken(&session.ends_with(end));

    assert_started_after_the_pause(ANOTHER_WORK, &session);
    assert_eq!(session.agent.works_started(), [W, ANOTHER_WORK]);
}

#[test]
fn one_session_is_at_work() {
    thread::scope(|scope| {
        for end in ["complete", "fail"] {
            scope.spawn(move || assert_that_the_next_work_waits_for(end));
        }
    });
}

#[test]
fn two_of_three_works() {
    let session = Session::that_waits_for_a_work();
    session.computer.allows_at_work(2);
    for work in [
        Reply::with_w(),
        Reply::with_another_work(),
        Reply::with_a_third_work(),
    ] {
        session.server.gets(work);
    }
    let _open = Accompanied::quickly_on(&session.computer);
    session
        .server
        .arrivals_until(&told_a_session_of(ANOTHER_WORK), LONGEST_WAIT);
    assert_that_nothing_is_asked_for_within(seconds(90), &session);
    assert_eq!(session.agent.works_started(), [W, ANOTHER_WORK]);

    assert_taken(&session.ends_with("complete"));

    assert_started_after_the_pause(THIRD_WORK, &session);
}

#[test]
fn a_step_waits_while_enough_sessions_are_at_work() {
    let session = Session::that_waits_for_a_work();
    let _watched = has_a_session_at_work_that_is_watched(W, &session);
    holds_a_step_that_waits(ANOTHER_WORK, &session);
    let rounds = TimedRounds::of(session);

    assert!(rounds.makes_a_round_at(0));

    assert_eq!(
        rounds.session.server.arrivals_since_the_last_look(),
        [told_as_completed(ANOTHER_WORK)]
    );
}

#[test]
fn a_round_names_each_session_at_work_and_the_step_that_the_server_did_not_take() {
    let session = Session::of_a_server_that_goes_on_after(
        answered_with(&[401]),
        TestAgent::that_starts_a_session(),
    );
    session.computer.allows_at_work(2);
    let _watched =
        [W, ANOTHER_WORK].map(|work| has_a_session_at_work_that_is_watched(work, &session));
    holds_a_step_that_waits(THIRD_WORK, &session);
    let rounds = TimedRounds::of(session);

    assert!(rounds.makes_a_round_at(0));

    let met = rounds.session.computer.text_of_the_last_round();
    for part in ["concurrent", "is 2", W, ANOTHER_WORK, THIRD_WORK, "401"] {
        assert!(met.contains(part), "{part}: {met}");
    }
    assert!(!rounds.makes_a_round_at(59));
}

#[test]
fn more_sessions_than_the_number() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    computer.allows_at_work(2);
    for work in [W, ANOTHER_WORK] {
        computer.holds_a_session_of(work, session.agent.leaves_a_session());
    }
    session.server.gets(Reply::with_a_third_work());
    let _open = Accompanied::quickly_on(computer);
    computer.waits_for_the_end_of_the_round();

    computer.replace_in_the_settings(r#""concurrent":2"#, r#""concurrent":1"#);
    assert_that_nothing_is_asked_for_within(seconds(60), &session);
    assert_taken(&session.ends_with("complete"));
    session
        .server
        .arrivals_until(&told_as_completed(W), LONGEST_WAIT);
    assert_that_nothing_is_asked_for_within(seconds(60), &session);
    assert_taken(&session.runs(&["complete", ANOTHER_WORK]));

    assert_started_after_the_pause(THIRD_WORK, &session);
}

#[test]
fn a_session_of_a_run() {
    let session = Session::that_waits_for_a_work();
    session.server.gets(Reply::with_w());
    assert_eq!(session.takes_work().status, Some(0));
    session.server.gets(Reply::with_another_work());
    session.server.arrivals_since_the_last_look();

    let _open = Accompanied::quickly_on(&session.computer);

    session.computer.waits_for_the_end_of_the_round();
    session.computer.waits_for_a_further_round();
    assert_that_nothing_is_asked_for_within(Duration::ZERO, &session);
    let run = session.takes_work();
    assert_eq!(run.output, format!("{ANOTHER_WORK}\n"), "{}", run.errors());
    assert_eq!(session.agent.works_started(), [W, ANOTHER_WORK]);
}

#[test]
fn a_session_ends_without_a_word() {
    let session = Session::that_waits_for_a_work();
    session
        .computer
        .holds_a_session_of(W, session.agent.leaves_a_session());
    let _watcher = session.is_watched();
    session.server.gets(Reply::with_another_work());
    let _open = Accompanied::quickly_on(&session.computer);
    session.computer.waits_for_the_end_of_the_round();

    kill(&session.agent.process_of_the_session());

    let started = told_a_session_of(ANOTHER_WORK);
    let limit = seconds(90) + ROOM_OF_A_BUSY_COMPUTER;
    let arrivals = session.server.arrivals_until(&started, limit);
    assert_eq!(
        said_beside_heartbeats_in(&arrivals),
        [
            &told_the_end_of_the_session_of(W),
            ASKED_FOR_A_WORK,
            &started
        ]
    );
}

#[test]
fn a_session_that_said_nothing_for_long() {
    let session = Session::that_waits_for_a_work();
    let _watched = has_a_session_at_work_that_is_watched(W, &session);
    File::options()
        .write(true)
        .open(session.computer.record_file(W))
        .unwrap()
        .set_modified(SystemTime::now() - SEVEN_DAYS)
        .unwrap();
    let rounds = TimedRounds::of(session);

    assert!(rounds.makes_a_round_at(0));

    let arrivals = rounds.session.server.arrivals_since_the_last_look();
    assert_eq!(arrivals, [""; 0]);
}

#[test]
fn an_end_that_the_server_did_not_take() {
    let session = Session::of_a_server_that_goes_on_after(
        answered_with(&[500]),
        TestAgent::that_starts_a_session(),
    );
    session
        .computer
        .holds_a_session_of(W, session.agent.leaves_a_session());
    assert_eq!(session.ends_with("complete").status, Some(1));
    session.server.gets(Reply::with_another_work());

    let _open = Accompanied::quickly_on(&session.computer);

    let started = told_a_session_of(ANOTHER_WORK);
    let arrivals = session.server.arrivals_until(&started, LONGEST_WAIT);
    let end = told_as_completed(W);
    assert_eq!(
        said_beside_heartbeats_in(&arrivals),
        [&end, &end, ASKED_FOR_A_WORK, &started]
    );
}

#[test]
fn a_start_that_failed_gives_no_session_that_counts() {
    thread::scope(|scope| {
        for reason in [
            Reason::AgentNotStarted,
            Reason::AgentFailed,
            Reason::HoldTooShort,
            Reason::OutcomeUnknown,
        ] {
            scope.spawn(move || {
                println!("{reason:?}");
                let session = Session::that_waits_for_a_work();
                session.computer.told_the_start_of(W, State::Failed(reason));
                session.server.gets(Reply::with_another_work());

                let _open = Accompanied::quickly_on(&session.computer);

                session
                    .server
                    .arrivals_until(&told_a_session_of(ANOTHER_WORK), LONGEST_WAIT);
            });
        }
    });
}
