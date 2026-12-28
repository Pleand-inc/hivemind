#![cfg(test)]

use super::errors_of_a_run_that_gets_no_work_from;
use crate::agent::TestAgent;
use crate::runs::{computer_of, ran_on};
use crate::server::{Reply, TestServer, answer_with};
use crate::work::W;

pub fn redirect(status: u16, address: &str) -> Reply {
    Reply::whole(answer_with(&format!("Location: {address}\r\n"), status, ""))
}

#[test]
fn a_redirect_of_the_request_for_a_work() {
    for status in [301, 302, 303, 307, 308] {
        let second = TestServer::that_gives_w();

        let errors = errors_of_a_run_that_gets_no_work_from(redirect(
            status,
            &format!("{}/holds", second.address()),
        ));

        assert!(errors.contains(&status.to_string()), "{errors}");
        assert_eq!(second.seen().connections, 0, "{status}");
    }
}

#[test]
fn a_redirect_to_the_server_itself() {
    errors_of_a_run_that_gets_no_work_from(redirect(302, "/elsewhere"));
}

#[test]
fn a_redirect_of_a_step() {
    for status in [302, 307] {
        let second = TestServer::with(vec![Reply::taken()]);
        let address = format!("{}/works/{W}/steps", second.address());
        let server = TestServer::with(vec![Reply::with_w(), redirect(status, &address)]);
        let agent = TestAgent::that_starts_a_session();

        ran_on(&computer_of(&server, &agent));

        assert_eq!(second.seen().connections, 0, "{status}");
        assert_eq!(server.seen().requests.len(), 2, "{status}");
    }
}
