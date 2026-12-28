#![cfg(test)]

use std::fs;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::computer::PROGRAM;
use crate::runs::{computer_of, ran_on, run_on, start};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, told_a_pull_request_of, told_a_session_of,
    told_as_completed,
};
use crate::session::{
    ANOTHER_ADDRESS, P, STEPS_IN_70_SECONDS, Session, assert_given_up_after_60_seconds,
    assert_taken, assert_waits_without_a_socket, errors_of_a_refused, replies_over_70_seconds,
};
use crate::work::{ANOTHER_WORK, W};

#[test]
fn two_persons_at_once() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after("echo yes | tell started\nsleep 5");
    let computer = computer_of(&server, &agent);
    let of_the_other = Session::answered(&[204]);
    let mut run = start(&mut run_on(&computer));
    agent.told("started");

    let command = of_the_other.ends_with("complete");

    assert!(run.still_runs());
    assert_taken(&command);
    assert_eq!(of_the_other.said(), [told_as_completed(W)]);
    assert_eq!(run.ended().status, Some(0));
}

#[test]
fn the_session_tells_a_step_before_the_run_has_told_the_start() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::taken(), Reply::taken()]);
    let agent = TestAgent::that_starts_a_session_after(&format!(
        "('{PROGRAM}' work complete {W}; echo $? | tell status) &\nsleep 3"
    ));
    let computer = computer_of(&server, &agent);

    let run = ran_on(&computer);

    assert_eq!(run.status, Some(0), "{}", run.errors());
    assert_eq!(agent.told("status"), "0\n");
    assert_eq!(
        server.seen().said(),
        [
            ASKED_FOR_A_WORK,
            &told_a_session_of(W),
            &told_as_completed(W)
        ]
    );
}

#[test]
fn two_sessions_at_once() {
    for work_of_the_second in [W, ANOTHER_WORK] {
        let around = tempfile::tempdir().unwrap();
        let answers = around.path().join("answers");
        let session = Session::with(vec![
            Reply::taken_once_there_is(answers.clone()),
            Reply::taken(),
            Reply::without_a_work(),
        ]);
        session
            .computer
            .told_the_start_of(ANOTHER_WORK, State::Started);
        let mut first = session.starts(&["link", W, P]);
        assert_eq!(session.server.next_arrival(), told_a_pull_request_of(W, P));
        let mut second = session.starts(&["link", work_of_the_second, ANOTHER_ADDRESS]);

        assert_waits_without_a_socket(&mut second);

        assert!(first.still_runs());
        fs::write(answers, "").unwrap();
        assert_taken(&first.ended());
        assert_taken(&second.ended());
        session.takes_work();
        assert_eq!(
            session.said(),
            [
                &told_a_pull_request_of(W, P),
                &told_a_pull_request_of(work_of_the_second, ANOTHER_ADDRESS),
                ASKED_FOR_A_WORK
            ]
        );
    }
}

#[test]
fn a_run_that_stays_at_work() {
    let without_a_work = vec![Reply::without_a_work(), Reply::without_a_work()];
    let session = Session::with([replies_over_70_seconds(), without_a_work].concat());
    session
        .computer
        .kept_pull_requests_of(ANOTHER_WORK, STEPS_IN_70_SECONDS);
    let mut run = session.starts_to_take_work();
    session.server.next_arrival();

    let command = session.links(P);

    assert!(run.still_runs());
    assert_given_up_after_60_seconds(&command);
    let errors = errors_of_a_refused(&command);
    assert!(errors.contains("hivemind is at work"), "{errors}");
    assert!(errors.contains("Run this command again"), "{errors}");
    assert_eq!(run.ended().status, Some(0));
    assert_eq!(session.takes_work().status, Some(0));
    let said = session.said();
    assert!(!said.contains(&told_a_pull_request_of(W, P)), "{said:#?}");
    assert_eq!(
        said[STEPS_IN_70_SECONDS..],
        [ASKED_FOR_A_WORK, ASKED_FOR_A_WORK]
    );
}
