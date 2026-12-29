#![cfg(test)]

use std::process::Command;
use std::time::{Duration, Instant};

use hivemind::record::State;
use hivemind::requests::SessionStep;

use crate::agent::TestAgent;
use crate::companions::Accompanied;
use crate::computer::address_with;
use crate::processes::{LONGEST_WAIT, kill, wait_until};
use crate::quick_watcher::{said_in, seconds};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, told_a_failed_start_of, told_a_pull_request_of, told_a_session_of,
    told_as_completed, told_as_failed, told_the_end_of_the_session_of,
};
use crate::session::{Session, answered_with};
use crate::work::{ANOTHER_WORK, THIRD_WORK, W};

fn number_of_the_processes_with(number: &str) -> String {
    let output = Command::new("ps")
        .args(["-o", "pid=", "-p", number])
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_work_is_handed_over_while_a_session_is_open() {
    let session = Session::that_waits_for_a_work();
    let began = Instant::now();
    let _open = Accompanied::quickly_on(&session.computer);
    let first = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    let second = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);

    session.server.gets(Reply::with_w());

    let step = told_a_session_of(W);
    let third = session.server.arrivals_until(&step, LONGEST_WAIT);
    assert_eq!(said_in(&[first.clone(), second].concat()).len(), 2);
    let gone = first[0].at - began;
    assert!(gone < Duration::from_secs(3), "{gone:?}");
    assert_eq!(said_in(&third), [ASKED_FOR_A_WORK, &step]);
    let fourth = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    assert_eq!(said_in(&fourth), [ASKED_FOR_A_WORK]);
    assert_eq!(session.agent.works_started(), [W]);
}

#[test]
fn two_works_wait() {
    let session = Session::that_waits_for_a_work();
    session.server.gets(Reply::with_w());
    session.server.gets(Reply::with_another_work());

    let _open = Accompanied::quickly_on(&session.computer);

    let last = told_a_session_of(ANOTHER_WORK);
    let arrivals = session.server.arrivals_until(&last, LONGEST_WAIT);
    assert_eq!(
        said_in(&arrivals),
        [
            ASKED_FOR_A_WORK,
            &told_a_session_of(W),
            ASKED_FOR_A_WORK,
            &last
        ]
    );
    assert_eq!(session.agent.works_started(), [W, ANOTHER_WORK]);
}

#[test]
fn steps_wait() {
    let session = Session::of_a_server_that_goes_on_after(
        answered_with(&[500]),
        TestAgent::that_starts_a_session(),
    );
    let computer = &session.computer;
    computer.kept_pull_requests_of(W, 1);
    computer.change_the_record_of(W, |record| {
        record.steps.keep(&SessionStep::WorkCompleted);
    });
    computer.told_the_start_of(ANOTHER_WORK, State::Started);
    computer.change_the_record_of(ANOTHER_WORK, |record| {
        record.steps.keep(&SessionStep::WorkFailed);
    });
    session.server.gets(Reply::with_a_third_work());

    let _open = Accompanied::quickly_on(computer);

    let of_w = told_a_pull_request_of(W, &address_with(1));
    let last = told_a_session_of(THIRD_WORK);
    let arrivals = session.server.arrivals_until(&last, LONGEST_WAIT);
    assert_eq!(
        said_in(&arrivals),
        [
            &of_w,
            &of_w,
            &told_as_completed(W),
            &told_as_failed(ANOTHER_WORK),
            ASKED_FOR_A_WORK,
            &last
        ]
    );
    assert_eq!(session.agent.works_started(), [THIRD_WORK]);
}

#[test]
fn a_round_whose_start_failed_is_followed_by_a_pause() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![
            Reply::with_w(),
            Reply::taken(),
            Reply::with_another_work(),
            Reply::taken(),
        ],
        TestAgent::that_runs("exit 1"),
    );

    let _open = Accompanied::quickly_on(&session.computer);

    let [first, second] = [W, ANOTHER_WORK].map(|work| {
        let step = told_a_failed_start_of(work, "agent-failed");
        session.server.arrivals_until(&step, LONGEST_WAIT)
    });
    let pause = second[0].at - first[1].at;
    assert!(pause >= seconds(29), "{pause:?}");
}

#[test]
fn a_watcher_that_ended_is_collected() {
    let session = Session::that_waits_for_a_work();
    session.server.gets(Reply::with_w());
    let _open = Accompanied::quickly_on(&session.computer);
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    let watcher = session.computer.watcher_of(W);

    kill(&session.agent.process_of_the_session());

    session
        .server
        .arrivals_until(&told_the_end_of_the_session_of(W), LONGEST_WAIT);
    wait_until("the end of the watcher and its collection", || {
        number_of_the_processes_with(&watcher).is_empty()
    });
}
