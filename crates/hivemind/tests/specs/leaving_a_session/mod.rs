#![cfg(test)]

mod archived;
mod begins_again;
mod failed;
mod left_behind;
mod not_archived;
mod not_told;
mod noted;
mod other_ends;
mod stayed_behind;
mod told;

use std::process::Command;

use crate::companions::{OpenSession, hook_on};
use crate::computer::Computer;
use crate::runs::{Ran, start_with};
use crate::server::{Reply, TestServer};
use crate::session_on_the_record::{
    S, assert_holds_each, computer_of_the_record_at, line_of_a_failure,
};

pub const THE_PERSON_LEFT: &str = r#""prompt_input_exit""#;
const NOT_KNOWN: &str = "It is not known whether the works of this session were let go of.";
const NOT_LET_GO_OF: &str = "The works of this session were not let go of.";
const WHAT_THE_PERSON_CAN_DO: [&str; 3] = [
    "A work that this session holds can stay held.",
    "resume this session",
    "ask another one to take it over by the name of the work",
];

pub struct LeftSession {
    pub server: TestServer,
    pub computer: Computer,
    pub open: OpenSession,
}

pub fn told_the_leaving_of(session: &str) -> String {
    format!(r#"PATCH /sessions/{session} {{"state":"left"}}"#)
}

pub fn input_of_an_end_with(beside: &str) -> String {
    format!(
        r#"{{"session_id":"{S}","transcript_path":"/Users/ada/.claude/projects/engine/{S}.jsonl","cwd":"/Users/ada/engine","hook_event_name":"SessionEnd"{beside}}}"#
    )
}

pub fn ended_for(reason: &str, hook: &mut Command) -> Ran {
    let input = input_of_an_end_with(&format!(r#","reason":{reason}"#));
    start_with(&input, hook).ended()
}

pub fn left_with(hook: &mut Command) -> Ran {
    ended_for(THE_PERSON_LEFT, hook)
}

pub fn assert_ends_without_a_word(ran: &Ran) {
    assert_eq!(ran.errors(), "");
    assert_eq!(ran.output, "");
    assert_eq!(ran.status, Some(0));
}

pub fn assert_says_that_it_is_not_known(ran: &Ran, happened: &str) {
    let line = line_of_a_failure(ran);
    assert!(line.starts_with(NOT_KNOWN), "{line}");
    assert_holds_each(&line, &[happened]);
    assert_holds_each(&line, &WHAT_THE_PERSON_CAN_DO);
}

fn assert_says_that_nothing_was_let_go_of(ran: &Ran, at_fault: &[&str]) {
    let line = line_of_a_failure(ran);
    assert!(line.starts_with(NOT_LET_GO_OF), "{line}");
    assert_holds_each(&line, at_fault);
    assert_holds_each(&line, &WHAT_THE_PERSON_CAN_DO);
}

impl LeftSession {
    pub fn answered_with(replies: Vec<Reply>) -> Self {
        let server = TestServer::with(replies);
        Self {
            computer: computer_of_the_record_at(&server.address()),
            open: OpenSession::new(),
            server,
        }
    }

    pub fn hook(&self) -> Command {
        hook_on(&self.computer, &self.open.process)
    }

    pub fn is_left(&self) -> Ran {
        left_with(&mut self.hook())
    }

    pub fn said(self) -> Vec<String> {
        self.server.seen().said()
    }
}
