#![cfg(test)]

use hivemind::requests::{Failure, Step};

use super::{ANSWER_WITH_W, asked_with, server_at, told_with, w};
use crate::server::{Reply, TestServer, answer_with};

fn redirect(status: u16, address: &str) -> Reply {
    Reply::whole(answer_with(&format!("Location: {address}\r\n"), status, ""))
}

#[test]
fn a_redirect_of_the_request_for_a_work() {
    for status in [301, 302, 303, 307, 308] {
        let second = TestServer::with(vec![Reply::of(200, ANSWER_WITH_W)]);

        let (result, _) = asked_with(redirect(status, &format!("{}/holds", second.address())));

        assert!(matches!(
            result.unwrap_err(),
            Failure::AnotherStatus(other) if other.as_u16() == status
        ));
        assert_eq!(second.seen().connections, 0, "{status}");
    }
}

#[test]
fn a_redirect_to_the_server_itself() {
    let server = TestServer::with(vec![
        redirect(302, "/elsewhere"),
        Reply::of(200, ANSWER_WITH_W),
    ]);

    server_at(&server.address()).next_work().unwrap_err();

    assert_eq!(server.seen().connections, 1);
}

#[test]
fn a_redirect_of_a_step() {
    for status in [302, 307] {
        let second = TestServer::with(vec![Reply::of(200, "")]);
        let address = format!("{}/works/{}/steps", second.address(), w().text());

        let (result, _) = told_with(redirect(status, &address), Step::SessionStarted);

        result.unwrap_err();
        assert_eq!(second.seen().connections, 0, "{status}");
    }
}
