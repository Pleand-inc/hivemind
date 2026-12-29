#![cfg(test)]

use std::fs;

use hivemind::record::State;

use crate::server::{
    ASKED_FOR_A_WORK, Reply, told_a_session_of, told_as_completed, told_as_failed,
};
use crate::session::{Session, answered_with, assert_kept_for_later, assert_taken};
use crate::work::{ANOTHER_WORK, THIRD_WORK, W};

#[test]
fn a_step_of_another_work_waits() {
    let session = Session::with(
        [
            answered_with(&[500, 204, 204]),
            vec![Reply::with_a_third_work(), Reply::taken()],
        ]
        .concat(),
    );
    session
        .computer
        .told_the_start_of(ANOTHER_WORK, State::Started);
    assert_kept_for_later(&session.runs(&["fail", ANOTHER_WORK]));

    assert_taken(&session.ends_with("complete"));

    assert_eq!(session.agent.works_started(), [""; 0]);
    assert_eq!(session.takes_work().status, Some(0));
    assert_eq!(
        session.said(),
        [
            &told_as_failed(ANOTHER_WORK),
            &told_as_completed(W),
            &told_as_failed(ANOTHER_WORK),
            ASKED_FOR_A_WORK,
            &told_a_session_of(THIRD_WORK)
        ]
    );
}

#[test]
fn the_record_of_another_work_is_broken() {
    let session = Session::answered(&[204]);
    fs::write(session.computer.record_file(ANOTHER_WORK), "{").unwrap();

    assert_taken(&session.ends_with("complete"));

    assert_eq!(session.said(), [told_as_completed(W)]);
}
