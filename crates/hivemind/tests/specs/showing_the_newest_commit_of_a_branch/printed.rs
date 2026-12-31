#![cfg(test)]

use std::time::Duration;

use super::{C, DEVELOP, assert_prints, computer_that_reaches, showing, shown_on, with_the_commit};
use crate::runs::{Ran, ran_with};
use crate::server::Reply;
use crate::session_on_the_record::{SessionOnTheRecord, assert_holds_each, line_of_a_failure};

const NOT_KNOWN: &str = "The server knows no commit of this branch.";
const NOT_READ: &str = "The newest commit was not read.";

fn assert_not_read(ran: &Ran, what_happened: &str) {
    let line = line_of_a_failure(ran);
    assert_holds_each(&line, &[NOT_READ, what_happened]);
    assert!(!line.contains(NOT_KNOWN), "{line}");
}

#[test]
fn a_commit_that_the_server_knows() {
    let (computer, _server) = computer_that_reaches(vec![with_the_commit(C)]);

    assert_prints(
        C,
        &ran_with(showing(&computer, &DEVELOP).current_dir(computer.home())),
    );
}

#[test]
fn a_branch_that_the_server_does_not_know() {
    let (computer, _server) = computer_that_reaches(vec![Reply::of(404, "")]);

    assert_eq!(line_of_a_failure(&shown_on(&computer)), NOT_KNOWN);
}

#[test]
fn no_answer_that_counts() {
    for (reply, what_happened) in [
        (Reply::silence(), "within 10 seconds"),
        (Reply::of(401, ""), "401"),
        (Reply::of(500, ""), "500"),
        (Reply::of(200, "{}"), "another form"),
    ] {
        let (computer, _server) = computer_that_reaches(vec![reply]);

        let ran = shown_on(&computer);

        assert_not_read(&ran, what_happened);
        assert!(ran.lasted < Duration::from_secs(12), "{:?}", ran.lasted);
    }
}

#[test]
fn an_address_at_which_nothing_listens() {
    let session = SessionOnTheRecord::that_reaches_no_server();

    assert_not_read(&shown_on(&session.computer), "gave no answer");
}
