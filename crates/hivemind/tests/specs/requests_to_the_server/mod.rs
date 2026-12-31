#![cfg(test)]

mod addresses;
mod answers;
mod answers_to_a_question;
mod appendings;
mod asking;
mod branches;
pub mod certificates;
mod ends_of_a_question;
mod ends_of_a_session;
mod followings;
mod heartbeats;
mod leavings;
mod listening;
mod pauses_of_a_question;
mod questions;
mod reasons;
mod record_answers;
mod record_at_a_start;
mod record_commands;
mod record_in_two_requests;
mod record_lists;
mod record_organizations;
mod record_refusals;
mod record_requests;
mod record_rules;
pub mod redirects;
mod retry_after;
mod session_steps;
mod signs;
mod statuses_at_a_start;
mod steps;
pub mod waiting;
mod works_for_a_person;

use crate::agent::TestAgent;
use crate::runs::{Ran, computer_of, ran_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, told_a_session_of};
use crate::work::W;

fn ran_without_a_work_from(reply: Reply) -> Ran {
    let server = TestServer::with(vec![reply, Reply::taken()]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);

    let ran = ran_on(&computer);

    let errors = ran.errors();
    assert_eq!(ran.status, Some(1), "{errors}");
    assert_eq!(agent.works_started(), [""; 0], "{errors}");
    assert!(!computer.folder().join("works").exists(), "{errors}");
    let seen = server.seen();
    assert_eq!(seen.said(), [ASKED_FOR_A_WORK], "{errors}");
    assert_eq!(seen.connections, 1, "{errors}");
    ran
}

fn errors_of_a_run_that_gets_no_work_from(reply: Reply) -> String {
    ran_without_a_work_from(reply).errors()
}

fn assert_that_w_is_started_after(reply: Reply) {
    let server = TestServer::with(vec![reply, Reply::taken()]);
    let agent = TestAgent::that_starts_a_session();

    let ran = ran_on(&computer_of(&server, &agent));

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    assert_eq!(agent.works_started(), [W]);
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &told_a_session_of(W)]
    );
}
