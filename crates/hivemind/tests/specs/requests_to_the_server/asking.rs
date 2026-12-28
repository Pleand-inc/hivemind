#![cfg(test)]

use super::certificates::Authority;
use crate::agent::TestAgent;
use crate::runs::{computer_at, computer_of, ran_on, ran_with, run_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, Seen, TestServer};
use crate::work::{KEY, W};

const PROXIES: [&str; 6] = [
    "ALL_PROXY",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "all_proxy",
    "https_proxy",
    "http_proxy",
];
const TRUSTS_THE_AUTHORITY_OF_A_TEST: bool = !cfg!(target_os = "macos");

fn seen_of_both_requests_at(path: &str) -> Seen {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_at(&format!("{}{path}", server.address()), &agent);
    assert_eq!(ran_on(&computer).status, Some(0));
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
fn a_proxy_in_the_environment() {
    for proxy in PROXIES {
        let second = TestServer::with(vec![Reply::of(500, "")]);
        let plain = TestServer::that_gives_w();
        let authority = Authority::new();
        let over_tls = authority.server_for("localhost");
        let agent = TestAgent::that_starts_a_session();

        for address in [plain.address(), over_tls.address_over_tls()] {
            let computer = computer_at(&address, &agent);
            ran_with(
                run_on(&computer)
                    .env(proxy, second.address())
                    .env("SSL_CERT_FILE", authority.file_in(computer.home())),
            );
        }

        assert_eq!(plain.seen().requests.len(), 2, "{proxy}");
        let seen = over_tls.seen();
        if TRUSTS_THE_AUTHORITY_OF_A_TEST {
            assert_eq!(seen.requests.len(), 2, "{proxy}");
        } else {
            assert_eq!(seen.connections, 1, "{proxy}");
        }
        assert_eq!(second.seen().connections, 0, "{proxy}");
    }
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
    let server = TestServer::with(vec![Reply::without_a_work()]);
    let agent = TestAgent::that_starts_a_session();

    ran_on(&computer_of(&server, &agent));

    assert_eq!(server.seen().said(), [ASKED_FOR_A_WORK]);
}
