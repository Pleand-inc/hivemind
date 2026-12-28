#![cfg(test)]

use hivemind::requests::{Failure, Reason, Reception, Step};

use super::{W, told_with};
use crate::server::Reply;

#[test]
fn each_step_has_its_body() {
    for (step, body) in [
        (Step::SessionStarted, r#"{"step":"session-started"}"#),
        (
            Step::StartFailed(Reason::AgentNotStarted),
            r#"{"step":"start-failed","reason":"agent-not-started"}"#,
        ),
        (
            Step::StartFailed(Reason::AgentFailed),
            r#"{"step":"start-failed","reason":"agent-failed"}"#,
        ),
        (
            Step::StartFailed(Reason::HoldTooShort),
            r#"{"step":"start-failed","reason":"hold-too-short"}"#,
        ),
        (
            Step::StartFailed(Reason::OutcomeUnknown),
            r#"{"step":"start-failed","reason":"outcome-unknown"}"#,
        ),
    ] {
        let (_, seen) = told_with(Reply::of(200, ""), step);

        assert_eq!(seen.requests.len(), 1);
        assert_eq!(
            seen.requests[0].line,
            format!("POST /works/{W}/steps HTTP/1.1")
        );
        assert_eq!(seen.requests[0].body, body);
    }
}

#[test]
fn a_step_holds_no_header_that_could_name_the_computer() {
    let (_, seen) = told_with(Reply::of(200, ""), Step::StartFailed(Reason::AgentFailed));

    let mut names: Vec<_> = seen.requests[0]
        .headers
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "accept",
            "authorization",
            "content-length",
            "content-type",
            "host",
            "user-agent"
        ]
    );
    let version_of_the_client = seen.requests[0].header("user-agent").unwrap();
    assert!(version_of_the_client.starts_with("ureq/"));
}

#[test]
fn the_server_has_the_step() {
    for (status, body) in [(200, r#"{"error":"no"}"#), (204, ""), (299, "")] {
        let (result, _) = told_with(Reply::of(status, body), Step::SessionStarted);

        assert_eq!(result.unwrap(), Reception::Taken, "{status}");
    }
}

#[test]
fn the_work_belongs_to_another_computer() {
    for status in [404, 409] {
        let (result, _) = told_with(Reply::of(status, ""), Step::SessionStarted);

        assert_eq!(result.unwrap(), Reception::NotOfThisComputer, "{status}");
    }
}

#[test]
fn the_server_does_not_take_the_step() {
    for status in [500, 503, 400, 401, 302] {
        let (result, seen) = told_with(Reply::of(status, ""), Step::SessionStarted);

        let refusal = result.unwrap_err();
        assert!(matches!(refusal, Failure::AnotherStatus(other) if other.as_u16() == status));
        assert_eq!(seen.requests.len(), 1, "{status}");
    }
    let (result, seen) = told_with(Reply::closed(), Step::SessionStarted);

    assert!(matches!(result.unwrap_err(), Failure::NoAnswer(_)));
    assert_eq!(seen.connections, 1);
}
