#![cfg(test)]

use std::process::Command;

use crate::agent::TestAgent;
use crate::runs::{computer_of, ran_on};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, Request, TestServer, told_a_failed_start_of, told_a_session_of,
};
use crate::work::W;

const FAILS: &str = "echo 'no login at /Users/ada'; exit 1";
pub const NAMES_OF_THE_HEADERS: [&str; 6] = [
    "accept",
    "authorization",
    "content-length",
    "content-type",
    "host",
    "user-agent",
];

fn said_in_two_runs_of(agent: &TestAgent, replies: Vec<Reply>) -> Vec<String> {
    let server = TestServer::with(replies);
    let computer = computer_of(&server, agent);
    ran_on(&computer);
    ran_on(&computer);
    server.seen().said()
}

fn said_when_the_step_is_answered_with(reply: Reply) -> Vec<String> {
    said_in_two_runs_of(
        &TestAgent::that_starts_a_session(),
        vec![Reply::with_w(), reply, Reply::without_a_work()],
    )
}

pub fn name_of_this_computer() -> String {
    let output = Command::new("uname").arg("-n").output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

pub fn names_of_the_headers_of(request: &Request) -> Vec<&str> {
    let mut names: Vec<_> = request
        .headers
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn a_session_was_started() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();

    ran_on(&computer_of(&server, &agent));

    let seen = server.seen();
    assert_eq!(seen.said(), [ASKED_FOR_A_WORK, &told_a_session_of(W)]);
    for (_, value) in &seen.requests[1].headers {
        for of_the_computer in [
            "7c5dcf5d",
            agent.folder().to_str().unwrap(),
            &name_of_this_computer(),
        ] {
            assert!(!value.contains(of_the_computer), "{value}");
        }
    }
}

#[test]
fn a_session_could_not_be_started() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(FAILS);

    let ran = ran_on(&computer_of(&server, &agent));

    assert!(ran.errors().contains("/Users/ada"));
    let seen = server.seen();
    assert_eq!(
        seen.said(),
        [ASKED_FOR_A_WORK, &told_a_failed_start_of(W, "agent-failed")]
    );
    let step = &seen.requests[1];
    for (_, value) in &step.headers {
        for of_the_computer in [
            "/Users/ada",
            agent.folder().to_str().unwrap(),
            &name_of_this_computer(),
        ] {
            assert!(!value.contains(of_the_computer), "{value}");
        }
    }
    assert_eq!(names_of_the_headers_of(step), NAMES_OF_THE_HEADERS);
}

#[test]
fn the_server_has_the_step() {
    for (status, body) in [(200, r#"{"error":"no"}"#), (204, ""), (299, "")] {
        assert_eq!(
            said_when_the_step_is_answered_with(Reply::of(status, body)),
            [ASKED_FOR_A_WORK, &told_a_session_of(W), ASKED_FOR_A_WORK],
            "{status}"
        );
    }
}

#[test]
fn the_work_belongs_to_another_computer() {
    for status in [409, 404] {
        assert_eq!(
            said_when_the_step_is_answered_with(Reply::of(status, "")),
            [ASKED_FOR_A_WORK, &told_a_session_of(W), ASKED_FOR_A_WORK],
            "{status}"
        );
    }
}

#[test]
fn the_server_gives_the_work_once_more_after_409() {
    let step = told_a_session_of(W);
    for status in [409, 404] {
        let said = said_in_two_runs_of(
            &TestAgent::that_starts_a_session(),
            vec![
                Reply::with_w(),
                Reply::of(status, ""),
                Reply::with_w(),
                Reply::taken(),
            ],
        );

        assert_eq!(said, [ASKED_FOR_A_WORK, &step, ASKED_FOR_A_WORK, &step]);
    }
}

fn assert_told_twice_when_answered_with(reply: Reply, agent: &TestAgent, step: &str) {
    let answered = String::from_utf8(reply.at_once.clone()).unwrap();

    let said = said_in_two_runs_of(
        agent,
        vec![
            Reply::with_w(),
            reply,
            Reply::taken(),
            Reply::without_a_work(),
        ],
    );

    assert_eq!(
        said,
        [ASKED_FOR_A_WORK, step, step, ASKED_FOR_A_WORK],
        "{answered:?}"
    );
}

#[test]
fn the_server_fails() {
    let failures = [500, 503, 400, 401, 302].map(|status| Reply::of(status, ""));
    for reply in failures.into_iter().chain([Reply::closed()]) {
        assert_told_twice_when_answered_with(
            reply,
            &TestAgent::that_starts_a_session(),
            &told_a_session_of(W),
        );
    }
}

#[test]
fn the_server_fails_at_a_start_that_failed() {
    assert_told_twice_when_answered_with(
        Reply::of(500, ""),
        &TestAgent::that_runs(FAILS),
        &told_a_failed_start_of(W, "agent-failed"),
    );
}
