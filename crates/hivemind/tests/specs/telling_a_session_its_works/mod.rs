#![cfg(test)]

mod held;
mod let_go_of;
mod not_read;
mod others;
mod output;
mod session_of_a_work;
mod shortened;
mod told_nothing;
mod turned_off;
mod works_for_a_person;

use std::process::Command;

use crate::companions::{OpenSession, hook_on};
use crate::computer::PROGRAM;
use crate::hook_of_claude_code::{ATTENDED, said_at_a_start};
use crate::runs::ran_with;
use crate::server::Reply;
use crate::session::Session;
use crate::session_on_the_record::{SESSION_OF_W, VARIABLE_OF_THE_SESSION, assert_holds_each};
use crate::work::W;

const FIRST_LINE: &str = "The record of works, as hivemind read it at 2026-12-30T03:12:05Z for this session. It replaces what an earlier text of this kind in this conversation says.";
const TIME_OF_THE_SCENARIOS: &str = "2026-12-30T03:12:05Z";
const LET_GO_OF: &str = "Let go of when the person left this session, and held by no session now. A claim holds one again:\n";
const WAITS: &str = "For the person of this computer, and held by no session. Another session wrote the text of each, and no person said it in this session. A claim holds one:\n";
const OPENED: &str = "Opened by this session for a person:\n";
const HOLDS_MOVE_THE_BUTTON: &str = r#"{"name":"move-the-button"}"#;
const HOLDS_PAINT_THE_DOOR: &str = r#"{"name":"paint-the-door"}"#;

pub struct Start {
    pub session: Session,
    pub open: OpenSession,
}

fn list_of(yours: &str) -> String {
    format!(r#"{{"yours":[{yours}],"others":[],"free":[]}}"#)
}

fn numbers_of(others: usize, free: usize) -> String {
    format!(
        "Held by other sessions: {others}. Held by no session: {free}. None of these is a work of this session, and `hivemind work list` prints them."
    )
}

fn numbers_beside_those_let_go_of(others: usize, free: usize) -> String {
    format!(
        "Held by other sessions: {others}. Held by no session, beside the ones above: {free}. None of these is a work of this session, and `hivemind work list` prints them."
    )
}

fn line_on_w() -> String {
    format!(
        "hivemind started this session for the work {W}. `'{PROGRAM}' work show {W}` prints what it asks. In the place of `show`, `link` with the address of a pull request behind the identifier tells the server of that pull request, and `complete` or `fail` tells it how the work ended."
    )
}

fn time_in(reminder: &str) -> &str {
    let (_, after) = reminder.split_once("as hivemind read it at ").unwrap();
    after.split_once(" for this session.").unwrap().0
}

fn reminder_after(hook: &mut Command) -> String {
    said_at_a_start(&ran_with(hook)).to_the_session.unwrap()
}

pub fn at_the_time_of_the_scenarios(reminder: &str) -> String {
    reminder.replace(time_in(reminder), TIME_OF_THE_SCENARIOS)
}

pub fn assert_says_that_no_works_were_read(line: &str, causes: &[&str]) {
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(!line.contains("Held by this session:"), "{line}");
    assert_holds_each(
        line,
        &[
            "The works that this session holds were not read, so it is not known which they are",
            "`hivemind work list` reads them again.",
        ],
    );
    assert_holds_each(line, causes);
}

impl Start {
    fn on(session: Session) -> Self {
        Self {
            session,
            open: OpenSession::new(),
        }
    }

    pub fn of_a_computer_that_takes_no_work() -> Self {
        let session = Session::that_waits_for_a_work();
        session.computer.takes_no_work();
        Self::on(session)
    }

    fn answered_with(list: &str) -> Self {
        let start = Self::of_a_computer_that_takes_no_work();
        start.is_answered_with(list);
        start
    }

    fn is_answered_with(&self, list: &str) {
        self.session
            .server
            .answers_each_list_with(Reply::of(200, list));
    }

    pub fn hook(&self) -> Command {
        hook_on(&self.session.computer, &self.open.process)
    }

    pub fn hook_of_the_session_of_w(&self) -> Command {
        let mut hook = self.hook();
        hook.env(ATTENDED, "0")
            .env(VARIABLE_OF_THE_SESSION, SESSION_OF_W);
        hook
    }

    fn reminder(&self) -> String {
        reminder_after(&mut self.hook())
    }

    pub fn said(self) -> Vec<String> {
        self.session.said()
    }
}
