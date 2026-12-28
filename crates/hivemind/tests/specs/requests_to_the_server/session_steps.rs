#![cfg(test)]

use std::fs;

use hivemind::record::State;
use hivemind::requests::Reason;

use super::steps::{NAMES_OF_THE_HEADERS, name_of_this_computer, names_of_the_headers_of};
use crate::agent::TestAgent;
use crate::computer::output_with;
use crate::runs::{computer_of, ran_on, ran_with, work_command_on};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, told_a_failed_start_of, told_a_pull_request_of,
    told_a_session_of, told_as_completed, told_as_failed,
};
use crate::session::{
    P, Session, answered_with, assert_kept_for_later, assert_taken, each_command_with_its_step,
    errors_of_a_refused,
};
use crate::work::W;

fn assert_that_no_header_tells_of_the_session(command_of_the_end: &str, end: &str) {
    let session = Session::answered(&[204, 204]);
    let folder = session.computer.home().join("Users/ada/engine");
    fs::create_dir_all(&folder).unwrap();

    for words in [vec!["link", W, P], vec![command_of_the_end, W]] {
        let output = output_with(
            work_command_on(&session.computer, &words).current_dir(&folder),
            b"The button moved",
        );
        assert_eq!(output.status.code(), Some(0));
    }

    let of_the_session = [
        "/Users/ada",
        session.agent.folder().to_str().unwrap(),
        &name_of_this_computer(),
        "The button moved",
    ]
    .map(str::to_owned);
    let seen = session.server.seen();
    assert_eq!(seen.said(), [&told_a_pull_request_of(W, P), end]);
    for request in &seen.requests {
        assert_eq!(names_of_the_headers_of(request), NAMES_OF_THE_HEADERS);
        for (_, value) in &request.headers {
            for text in &of_the_session {
                assert!(!value.contains(text), "{value}");
            }
        }
    }
}

#[test]
fn a_session_tells_its_steps() {
    assert_that_no_header_tells_of_the_session("complete", &told_as_completed(W));
    assert_that_no_header_tells_of_the_session("fail", &told_as_failed(W));
}

#[test]
fn the_work_belongs_to_another_computer_when_its_session_tells_a_step() {
    for status in [409, 404] {
        let session =
            Session::with([answered_with(&[status, 204]), vec![Reply::without_a_work()]].concat());
        errors_of_a_refused(&session.links(P));

        assert_taken(&session.ends_with("complete"));
        session.takes_work();

        assert_eq!(
            session.said(),
            [
                &told_a_pull_request_of(W, P),
                &told_as_completed(W),
                ASKED_FOR_A_WORK
            ]
        );
    }
}

#[test]
fn the_server_fails_at_a_step_of_the_session() {
    for (command, step) in each_command_with_its_step() {
        let session =
            Session::with([answered_with(&[500, 204]), vec![Reply::without_a_work()]].concat());
        assert_kept_for_later(&session.runs(&command));

        assert_eq!(session.takes_work().status, Some(0));

        assert_eq!(session.said(), [&step, &step, ASKED_FOR_A_WORK]);
    }
}

#[test]
fn two_pull_requests_and_an_end_wait() {
    let another = "https://code.example/ada/engine/pull/9";
    let session = Session::with(vec![
        Reply::closed(),
        Reply::closed(),
        Reply::closed(),
        Reply::taken(),
        Reply::taken(),
        Reply::taken(),
        Reply::without_a_work(),
    ]);
    assert_kept_for_later(&session.links(P));
    assert_kept_for_later(&session.links(another));
    assert_kept_for_later(&session.ends_with("fail"));
    session.server.arrivals_since_the_last_look();

    assert_eq!(session.takes_work().status, Some(0));

    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [
            &told_a_pull_request_of(W, P),
            &told_a_pull_request_of(W, another),
            &told_as_failed(W),
            ASKED_FOR_A_WORK
        ]
    );
}

#[test]
fn a_step_before_it_waits() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::of(500, ""),
        Reply::taken(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(1));

    assert_taken(&ran_with(&mut work_command_on(&computer, &["link", W, P])));

    let start = told_a_session_of(W);
    assert_eq!(
        server.seen().said(),
        [
            ASKED_FOR_A_WORK,
            &start,
            &start,
            &told_a_pull_request_of(W, P)
        ]
    );
}

#[test]
fn a_step_before_it_that_is_given_up_does_not_hold_it_back() {
    let session = Session::answered(&[500, 409, 204]);
    assert_kept_for_later(&session.links(P));

    assert_taken(&session.ends_with("complete"));

    let pull_request = told_a_pull_request_of(W, P);
    assert_eq!(
        session.said(),
        [pull_request.clone(), pull_request, told_as_completed(W)]
    );
}

#[test]
fn a_step_before_it_still_waits() {
    let session = Session::answered(&[500, 500]);

    assert_kept_for_later(&session.links(P));
    assert_kept_for_later(&session.ends_with("complete"));

    let pull_request = told_a_pull_request_of(W, P);
    assert_eq!(session.said(), [pull_request.clone(), pull_request]);
}

#[test]
fn a_step_after_the_end() {
    let session = Session::answered(&[204]);
    assert_taken(&session.ends_with("complete"));

    errors_of_a_refused(&session.links(P));

    assert_eq!(session.said(), [told_as_completed(W)]);
}

#[test]
fn a_start_whose_end_is_not_known() {
    let server = TestServer::with(vec![
        Reply::taken(),
        Reply::without_a_work(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    computer.took(W, "Move the button to the left");
    assert_eq!(ran_on(&computer).status, Some(0));

    assert_taken(&ran_with(&mut work_command_on(&computer, &["link", W, P])));

    assert_eq!(
        server.seen().said(),
        [
            &told_a_failed_start_of(W, "outcome-unknown"),
            ASKED_FOR_A_WORK,
            &told_a_pull_request_of(W, P)
        ]
    );
}

#[test]
fn a_start_that_failed() {
    for reason in [
        Reason::AgentNotStarted,
        Reason::AgentFailed,
        Reason::HoldTooShort,
    ] {
        let session = Session::answered(&[]);
        session.computer.told_the_start_of(W, State::Failed(reason));

        for (command, _) in each_command_with_its_step() {
            errors_of_a_refused(&session.runs(&command));
        }

        assert_eq!(session.said(), [""; 0]);
    }
}

#[test]
fn a_start_that_is_known_as_unknown_can_get_further_steps() {
    let session = Session::answered(&[204]);
    session
        .computer
        .told_the_start_of(W, State::Failed(Reason::OutcomeUnknown));

    assert_taken(&session.links(P));

    assert_eq!(session.said(), [told_a_pull_request_of(W, P)]);
}
