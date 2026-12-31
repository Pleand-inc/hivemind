#![cfg(test)]

use super::certificates::Authority;
use super::redirects::redirect;
use super::waiting::{assert_given_up_after_10_seconds, slowly};
use crate::runs::ran_with;
use crate::server::{Reply, TestServer, answer};
use crate::session_on_the_record::line_of_a_failure;
use crate::showing_the_newest_commit_of_a_branch::{
    C, DEVELOP, assert_prints, computer_that_reaches, showing, shown_on, with_the_commit,
};
use crate::work::KEY;

const COMMIT_OF_64_DIGITS: &str =
    "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const LARGEST_ANSWER: usize = 1_000_000;

#[test]
fn a_branch() {
    for (words, path) in [
        (DEVELOP, "ada/engine/branches/develop"),
        (
            ["Ada-1/engine_2.js", "release/1 ü%?#"],
            "Ada-1/engine_2.js/branches/release%2F1%20%C3%BC%25%3F%23",
        ),
    ] {
        let (computer, server) = computer_that_reaches(vec![with_the_commit(C)]);
        let address = server.address();
        computer.replace_in_the_settings(&address, &format!("{address}/hivemind"));

        assert_prints(C, &ran_with(&mut showing(&computer, &words)));

        let requests = server.seen().requests;
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        assert_eq!(
            request.line,
            format!("GET /hivemind/repositories/{path} HTTP/1.1")
        );
        assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
        assert_eq!(request.header("content-type"), None);
        assert_eq!(request.body, "");
        let holding_the_key = request
            .headers
            .iter()
            .filter(|(_, value)| value.contains(KEY));
        assert_eq!(holding_the_key.count(), 1);
    }
}

#[test]
fn a_redirect_of_the_request_for_a_branch() {
    let second = TestServer::with(vec![with_the_commit(C)]);
    let (computer, _server) = computer_that_reaches(vec![redirect(302, &second.address())]);

    let line = line_of_a_failure(&shown_on(&computer));

    assert!(line.contains("302"), "{line}");
    assert_eq!(second.seen().connections, 0);
}

#[test]
fn a_proxy_at_the_request_for_a_branch() {
    let second = TestServer::with(Vec::new());
    let (computer, _server) = computer_that_reaches(vec![with_the_commit(C)]);

    assert_prints(
        C,
        &ran_with(showing(&computer, &DEVELOP).env("ALL_PROXY", second.address())),
    );

    assert_eq!(second.seen().connections, 0);
}

#[test]
fn a_certificate_that_the_system_does_not_trust_at_the_request_for_a_branch() {
    let over_tls = Authority::new().server_for("localhost");
    let (computer, server) = computer_that_reaches(Vec::new());
    computer.replace_in_the_settings(&server.address(), &over_tls.address_over_tls());

    let line = line_of_a_failure(&shown_on(&computer));

    assert!(line.contains("certificate"), "{line}");
    assert_eq!(over_tls.seen().requests.len(), 0);
}

#[test]
fn a_body_that_does_not_end() {
    let whole = String::from_utf8(answer(200, &format!(r#"{{"commit":"{C}"}}"#))).unwrap();
    let (head, body) = whole.split_once("\r\n\r\n").unwrap();
    let (computer, server) = computer_that_reaches(vec![slowly(
        format!("{head}\r\n\r\n").as_bytes(),
        body.as_bytes().to_vec(),
    )]);

    let ran = shown_on(&computer);

    line_of_a_failure(&ran);
    assert_given_up_after_10_seconds(&ran);
    assert_eq!(server.seen().requests.len(), 1);
}

fn answer_with_bytes(count: usize) -> String {
    let with = |more: &str| format!(r#"{{"commit":"{C}","more":"{more}"}}"#);
    let answer = with(&"a".repeat(count - with("").len()));
    assert_eq!(answer.len(), count);
    answer
}

#[test]
fn an_answer_with_more_than_the_commit() {
    let beside = format!(r#"{{"commit":"{C}","mergedAt":"2026-12-31T10:00:00.000Z"}}"#);
    for (body, commit) in [
        (beside, C),
        (
            format!(r#"{{"commit":"{COMMIT_OF_64_DIGITS}"}}"#),
            COMMIT_OF_64_DIGITS,
        ),
        (answer_with_bytes(LARGEST_ANSWER), C),
    ] {
        let (computer, _server) = computer_that_reaches(vec![Reply::of(200, &body)]);

        assert_prints(commit, &shown_on(&computer));
    }
}

#[test]
fn answers_that_give_no_commit() {
    let with = |commit: &str| (200, format!(r#"{{"commit":{commit}}}"#));
    let in_quotes = |commit: &str| with(&format!(r#""{commit}""#));
    let fits = format!(r#"{{"commit":"{C}"}}"#);
    for (status, body) in [
        (200, "{}".to_owned()),
        with("null"),
        in_quotes(&"a".repeat(39)),
        in_quotes(&"a".repeat(41)),
        in_quotes(&"a".repeat(63)),
        in_quotes(&"a".repeat(65)),
        in_quotes(&"g".repeat(40)),
        in_quotes(&C.to_uppercase()),
        in_quotes("--upload-pack=x"),
        (200, format!(r#"["{C}"]"#)),
        (200, C.to_owned()),
        (200, answer_with_bytes(LARGEST_ANSWER + 1)),
        (201, fits.clone()),
        (404, fits.clone()),
        (500, fits),
    ] {
        let (computer, _server) = computer_that_reaches(vec![Reply::of(status, &body)]);

        line_of_a_failure(&shown_on(&computer));
    }
}
