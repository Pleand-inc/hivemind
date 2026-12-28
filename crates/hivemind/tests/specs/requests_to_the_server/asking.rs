#![cfg(test)]

use hivemind::requests::Step;

use super::{ANSWER_WITH_W, KEY, W, asked_with, server_at, w};
use crate::server::{Reply, Seen, TestServer};

fn seen_of_both_requests_at(path: &str) -> Seen {
    let server = TestServer::with(vec![Reply::of(200, ANSWER_WITH_W), Reply::of(200, "")]);
    let computer = server_at(&format!("{}{path}", server.address()));
    computer.next_work().unwrap();
    computer.tell(Step::SessionStarted, &w()).unwrap();
    server.seen()
}

fn assert_that_the_requests_stand_under(folder: &str, path: &str) {
    let lines: Vec<_> = seen_of_both_requests_at(path)
        .requests
        .into_iter()
        .map(|request| request.line)
        .collect();
    assert_eq!(
        lines,
        [
            format!("POST {folder}/holds HTTP/1.1"),
            format!("POST {folder}/works/{W}/steps HTTP/1.1"),
        ],
        "{path:?}"
    );
}

#[test]
fn an_address_with_a_path() {
    assert_that_the_requests_stand_under("/hivemind", "/hivemind");
    assert_that_the_requests_stand_under("/hivemind", "/hivemind/");
}

#[test]
fn an_address_without_a_path() {
    assert_that_the_requests_stand_under("", "");
    assert_that_the_requests_stand_under("", "/");
}

#[test]
fn the_two_requests() {
    let seen = seen_of_both_requests_at("");

    assert_eq!(seen.requests.len(), 2);
    for request in seen.requests {
        assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
        assert_eq!(request.header("content-type"), Some("application/json"));
        serde_json::from_str::<serde::de::IgnoredAny>(&request.body).unwrap();
        assert!(!request.line.contains(KEY));
        assert!(!request.body.contains(KEY));
        let headers_with_the_key = request
            .headers
            .iter()
            .filter(|(name, value)| name.contains(KEY) || value.contains(KEY));
        assert_eq!(headers_with_the_key.count(), 1);
    }
}

#[test]
fn a_computer_asks() {
    let (_, seen) = asked_with(Reply::of(200, r#"{"work":null}"#));

    assert_eq!(seen.requests.len(), 1);
    assert_eq!(seen.requests[0].line, "POST /holds HTTP/1.1");
    assert_eq!(seen.requests[0].body, r#"{"kinds":["session"]}"#);
}
