#![cfg(test)]

use crate::agent::TestAgent;
use crate::computer::{Computer, give};
use crate::runs::{computer_of, ran_on};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, told_a_failed_start_of, told_a_pull_request_of,
    told_a_session_of, told_as_completed,
};
use crate::session::{P, Session, answered_with, assert_taken};
use crate::work::{ANSWER_WITH_W, W, answer_with_w_held_for};

const FAILS_THE_FIRST_TIME: &str = r#"[ "$(wc -l < "$here/starts")" -gt 1 ]"#;

fn assert_that_w_is_not_started_again_on(computer: &Computer) {
    let ran = ran_on(computer);

    assert_eq!(ran.status, Some(1));
    assert_eq!(ran.output, "");
    assert!(ran.errors().contains(W));
    assert!(ran.errors().contains("was started before"));
}

fn arrivals_after_the_work_was_given_once_more(session: &Session) -> Vec<String> {
    session.server.arrivals_since_the_last_look();
    assert_that_w_is_not_started_again_on(&session.computer);
    assert_eq!(session.agent.works_started(), [W]);
    session.server.arrivals_since_the_last_look()
}

#[test]
fn the_server_gives_a_work_that_ended() {
    let given_and_three_steps_taken = [vec![Reply::with_w()], answered_with(&[204, 204, 204])];
    let session = Session::not_started_yet_with(
        [
            given_and_three_steps_taken.concat(),
            given_and_three_steps_taken.concat(),
        ]
        .concat(),
    );
    assert_eq!(session.takes_work().status, Some(0));
    assert_taken(&session.links(P));
    assert_taken(&session.ends_with("complete"));

    let arrivals = arrivals_after_the_work_was_given_once_more(&session);

    assert_eq!(
        arrivals,
        [
            ASKED_FOR_A_WORK,
            &told_a_session_of(W),
            &told_a_pull_request_of(W, P),
            &told_as_completed(W)
        ]
    );
}

#[test]
fn the_server_gives_a_work_that_ended_and_does_not_take_its_first_step() {
    let session = Session::not_started_yet_with(
        [
            vec![Reply::with_w()],
            answered_with(&[204, 204]),
            vec![Reply::with_w()],
            answered_with(&[500, 204, 204]),
            vec![Reply::without_a_work()],
        ]
        .concat(),
    );
    assert_eq!(session.takes_work().status, Some(0));
    assert_taken(&session.ends_with("complete"));

    let arrivals = arrivals_after_the_work_was_given_once_more(&session);

    let start = told_a_session_of(W);
    assert_eq!(arrivals, [ASKED_FOR_A_WORK, &start]);
    assert_eq!(session.takes_work().status, Some(0));
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [&start, &told_as_completed(W), ASKED_FOR_A_WORK]
    );
}

fn assert_told_twice(server: TestServer, reason: &str) {
    let step = told_a_failed_start_of(W, reason);
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &step, ASKED_FOR_A_WORK, &step]
    );
}

#[test]
fn the_server_gives_a_work_twice() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::with_w(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(0));

    assert_that_w_is_not_started_again_on(&computer);

    assert_eq!(agent.works_started(), [W]);
    let step = told_a_session_of(W);
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &step, ASKED_FOR_A_WORK, &step]
    );
}

#[test]
fn a_step_that_is_told_once_more_and_not_taken_waits() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::with_w(),
        Reply::of(500, ""),
        Reply::taken(),
        Reply::without_a_work(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(0));

    assert_that_w_is_not_started_again_on(&computer);
    assert_eq!(ran_on(&computer).status, Some(0));

    let step = told_a_session_of(W);
    assert_eq!(
        server.seen().said()[2..],
        [ASKED_FOR_A_WORK, &step, &step, ASKED_FOR_A_WORK]
    );
}

#[test]
fn the_server_gives_a_work_whose_agent_failed() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::with_w(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_runs(FAILS_THE_FIRST_TIME);
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(1));

    assert_that_w_is_not_started_again_on(&computer);

    assert_eq!(agent.works_started(), [W]);
    assert_told_twice(server, "agent-failed");
}

#[test]
fn the_server_gives_a_work_whose_agent_was_not_started() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::with_w(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    give(&agent.program(), 0o644);
    assert_eq!(ran_on(&computer).status, Some(1));
    give(&agent.program(), 0o755);

    assert_that_w_is_not_started_again_on(&computer);

    assert_eq!(agent.works_started(), [""; 0]);
    assert_told_twice(server, "agent-not-started");
}

#[test]
fn the_server_gives_a_work_whose_hold_was_too_short() {
    let server = TestServer::with(vec![
        Reply::of(200, &answer_with_w_held_for(29)),
        Reply::taken(),
        Reply::with_w(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(1));

    assert_that_w_is_not_started_again_on(&computer);

    assert_eq!(agent.works_started(), [""; 0]);
    assert_told_twice(server, "hold-too-short");
}

#[test]
fn the_server_gives_a_work_whose_outcome_is_unknown() {
    let server = TestServer::with(vec![
        Reply::taken(),
        Reply::without_a_work(),
        Reply::with_w(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    computer.took(W, "Move the button to the left");
    assert_eq!(ran_on(&computer).status, Some(0));

    assert_that_w_is_not_started_again_on(&computer);

    assert_eq!(agent.works_started(), [""; 0]);
    let step = told_a_failed_start_of(W, "outcome-unknown");
    assert_eq!(
        server.seen().said(),
        [&step, ASKED_FOR_A_WORK, ASKED_FOR_A_WORK, &step]
    );
}

#[test]
fn the_answer_with_the_work_was_lost() {
    let server = TestServer::with(vec![Reply::closed(), Reply::with_w(), Reply::taken()]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(1));
    assert_eq!(agent.works_started(), [""; 0]);

    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(agent.works_started(), [W]);
}

#[test]
fn the_text_was_changed_on_the_web() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::of(200, &ANSWER_WITH_W.replace("left", "right")),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    ran_on(&computer);
    ran_on(&computer);

    let shown = String::from_utf8(computer.shown(W).stdout).unwrap();

    assert!(shown.ends_with("\n> Move the button to the left\n"));
    assert_eq!(server.seen().requests.len(), 4);
}
