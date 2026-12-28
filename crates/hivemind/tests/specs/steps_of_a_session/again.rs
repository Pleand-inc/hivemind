#![cfg(test)]

use crate::server::{ASKED_FOR_A_WORK, Reply, told_a_pull_request_of, told_as_completed};
use crate::session::{
    ANOTHER_ADDRESS, P, Session, answered_with, assert_kept_for_later, assert_taken,
    assert_told_before, each_command_with_its_step, errors_of_a_refused,
};
use crate::work::W;

#[test]
fn a_command_runs_twice() {
    for (command, step) in each_command_with_its_step() {
        let session = Session::answered(&[204]);
        assert_taken(&session.runs(&command));

        assert_told_before(&session.runs(&command));

        assert_eq!(session.said(), [step]);
    }
}

#[test]
fn a_pull_request_that_was_told_before_the_last_one() {
    let session = Session::answered(&[204, 204]);
    assert_taken(&session.links(P));
    assert_taken(&session.links(ANOTHER_ADDRESS));

    assert_told_before(&session.links(P));

    assert_eq!(
        session.said(),
        [
            told_a_pull_request_of(W, P),
            told_a_pull_request_of(W, ANOTHER_ADDRESS)
        ]
    );
}

#[test]
fn two_addresses_that_differ_in_one_letter() {
    let with_a_capital = "https://code.example/Ada/engine/pull/12";
    let session = Session::answered(&[204, 204]);

    assert_taken(&session.links(P));
    assert_taken(&session.links(with_a_capital));

    assert_eq!(
        session.said(),
        [
            told_a_pull_request_of(W, P),
            told_a_pull_request_of(W, with_a_capital)
        ]
    );
}

#[test]
fn another_step_of_the_work_waits() {
    let session = Session::answered(&[204, 500, 500, 204]);
    assert_taken(&session.links(P));
    assert_kept_for_later(&session.links(ANOTHER_ADDRESS));

    let while_the_server_fails = session.links(P);
    let when_it_is_back = session.links(P);

    assert_kept_for_later(&while_the_server_fails);
    let errors = while_the_server_fails.errors();
    assert!(errors.contains("was told before"), "{errors}");
    assert_told_before(&when_it_is_back);
    let waited = told_a_pull_request_of(W, ANOTHER_ADDRESS);
    assert_eq!(
        session.said(),
        [
            told_a_pull_request_of(W, P),
            waited.clone(),
            waited.clone(),
            waited
        ]
    );
}

#[test]
fn the_step_was_given_up() {
    for status in [409, 404] {
        let session = Session::answered(&[status]);
        errors_of_a_refused(&session.links(P));

        assert_told_before(&session.links(P));

        assert_eq!(session.said(), [told_a_pull_request_of(W, P)]);
    }
}

#[test]
fn the_step_waits() {
    let session =
        Session::with([answered_with(&[500, 204]), vec![Reply::without_a_work()]].concat());
    assert_kept_for_later(&session.ends_with("complete"));

    assert_taken(&session.ends_with("complete"));
    session.takes_work();

    let step = told_as_completed(W);
    assert_eq!(session.said(), [&step, &step, ASKED_FOR_A_WORK]);
}

#[test]
fn a_step_that_is_taken_while_a_later_one_waits() {
    let session = Session::answered(&[500, 500, 204, 500]);
    assert_kept_for_later(&session.links(P));
    assert_kept_for_later(&session.links(ANOTHER_ADDRESS));

    assert_taken(&session.links(P));

    let first = told_a_pull_request_of(W, P);
    assert_eq!(
        session.said(),
        [
            first.clone(),
            first.clone(),
            first,
            told_a_pull_request_of(W, ANOTHER_ADDRESS)
        ]
    );
}
