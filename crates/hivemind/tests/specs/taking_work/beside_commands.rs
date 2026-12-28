#![cfg(test)]

use std::fs;
use std::time::Duration;

use crate::server::{
    ASKED_FOR_A_WORK, Reply, told_a_pull_request_of, told_a_session_of, told_as_completed,
};
use crate::session::{
    ANOTHER_ADDRESS, P, STEPS_IN_70_SECONDS, Session, assert_given_up_after_60_seconds,
    assert_taken, assert_waits_without_a_socket, errors_of_a_refused, replies_over_70_seconds,
};
use crate::work::{ANOTHER_WORK, W};

#[test]
fn a_command_is_at_work() {
    let around = tempfile::tempdir().unwrap();
    let answers = around.path().join("answers");
    let session = Session::with(vec![
        Reply::taken_once_there_is(answers.clone()),
        Reply::with_another_work(),
        Reply::taken(),
    ]);
    let mut command = session.starts(&["complete", W]);
    assert_eq!(session.server.next_arrival(), told_as_completed(W));
    let mut run = session.starts_to_take_work();

    assert_waits_without_a_socket(&mut run);

    assert!(command.still_runs());
    fs::write(answers, "").unwrap();
    assert_taken(&command.ended());
    assert_eq!(run.ended().status, Some(0));
    assert_eq!(session.agent.works_started(), [ANOTHER_WORK]);
    assert_eq!(
        session.said(),
        [
            &told_as_completed(W),
            ASKED_FOR_A_WORK,
            &told_a_session_of(ANOTHER_WORK)
        ]
    );
}

#[test]
fn a_run_and_a_command_wait_for_one_command() {
    let around = tempfile::tempdir().unwrap();
    let answers = around.path().join("answers");
    let taken_and_without_a_work = Reply::without_a_work();
    let session = Session::with(vec![
        Reply::taken_once_there_is(answers.clone()),
        taken_and_without_a_work.clone(),
        taken_and_without_a_work,
    ]);
    let first = session.starts(&["link", W, P]);
    assert_eq!(session.server.next_arrival(), told_a_pull_request_of(W, P));
    let mut run = session.starts_to_take_work();
    let mut second = session.starts(&["link", W, ANOTHER_ADDRESS]);
    assert_waits_without_a_socket(&mut run);
    assert_waits_without_a_socket(&mut second);
    fs::write(answers, "").unwrap();

    for ran in [first.ended(), run.ended(), second.ended()] {
        assert_eq!(ran.status, Some(0), "{}", ran.errors());
        assert!(ran.lasted < Duration::from_secs(20), "{:?}", ran.lasted);
    }

    let said = session.said();
    assert_eq!(said.len(), 3, "{said:#?}");
    assert!(said.contains(&told_a_pull_request_of(W, ANOTHER_ADDRESS)));
}

#[test]
fn a_command_that_stays_at_work() {
    let session = Session::with([replies_over_70_seconds(), vec![Reply::taken()]].concat());
    session
        .computer
        .kept_pull_requests_of(W, STEPS_IN_70_SECONDS);
    let mut command = session.starts(&["complete", W]);
    session.server.next_arrival();

    let run = session.takes_work();

    assert!(command.still_runs());
    assert_given_up_after_60_seconds(&run);
    let errors = errors_of_a_refused(&run);
    assert!(
        errors.contains("The step of a session is being told"),
        "{errors}"
    );
    assert_taken(&command.ended());
    let said = session.said();
    assert!(!said.contains(&ASKED_FOR_A_WORK.to_owned()), "{said:#?}");
    assert_eq!(said.len(), STEPS_IN_70_SECONDS + 1);
}
