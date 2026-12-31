#![cfg(test)]

mod causes;
mod kept;
mod others;
mod passing;
mod starts;
mod turned_off;
mod under_the_line_on_the_companion;
mod values;
mod words;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::hook_of_claude_code::{SaidAtAStart, said_at_a_start};
use crate::runs::start_with;
use crate::server::Reply;
use crate::session_on_the_record::{S, VARIABLE_OF_THE_SESSION};
use crate::telling_a_session_its_works::Start;
use crate::work::{ANOTHER_WORK, W};

pub const STARTUP: &str = r#"{"hook_event_name":"SessionStart","source":"startup"}"#;
pub const COMPACTION: &str = r#"{"hook_event_name":"SessionStart","source":"compact"}"#;
const WHAT_HAPPENED: &str = " hivemind did not reach the record of works. This session does not know its works, and others do not see what it begins. ";
pub const THE_KEY_IS_NOT_TAKEN: &str = "The server does not take the key of this computer (status 401). Set the one that the server gave it: <a command that prints the key> | hivemind key set";

type Spoil = fn(&Start, &mut Command);

pub struct Notice {
    pub time: String,
    pub cause: String,
}

pub fn notice_in(line: &str) -> Notice {
    assert_eq!(line.lines().count(), 1, "{line}");
    let (time, cause) = line
        .strip_prefix("At ")
        .and_then(|line| line.split_once(WHAT_HAPPENED))
        .unwrap_or_else(|| panic!("{line}"));
    Notice {
        time: time.to_owned(),
        cause: cause.to_owned(),
    }
}

pub fn said_after(input: &str, hook: &mut Command) -> SaidAtAStart {
    said_at_a_start(&start_with(input, hook).ended())
}

pub fn notice_after(input: &str, hook: &mut Command) -> Notice {
    notice_in(&said_after(input, hook).to_the_person.unwrap())
}

pub fn cause_told_by(hook: &mut Command) -> String {
    notice_after(STARTUP, hook).cause
}

pub fn no_record_at_the_address_in(settings: &str, status: u16) -> String {
    format!(
        r#"No record of works stands at the address in {settings} (status {status}). Correct "server" there."#
    )
}

pub fn no_record_kept_at_the_address_in(settings: &str) -> String {
    format!(
        r#"The server at the address in {settings} keeps no record of works. Write "remind": false into that file."#
    )
}

fn has_no_settings_file(start: &Start, _: &mut Command) {
    fs::remove_file(start.session.computer.settings_file()).unwrap();
}

fn has_settings_with_a_key_that_does_not_exist(start: &Start, _: &mut Command) {
    start
        .session
        .computer
        .replace_in_the_settings(r#""take""#, r#""takes":true,"take""#);
}

fn has_no_key(start: &Start, _: &mut Command) {
    fs::remove_file(start.session.computer.key_file()).unwrap();
}

fn has_no_id(_: &Start, hook: &mut Command) {
    hook.env_remove(VARIABLE_OF_THE_SESSION);
}

fn is_named_by_the_records_of_two_works(start: &Start, _: &mut Command) {
    for work in [W, ANOTHER_WORK] {
        start.session.computer.holds_the_id_of_a_session_of(work, S);
    }
}

fn has_a_file_in_the_place_of_the_records(start: &Start, _: &mut Command) {
    fs::write(start.folder_of_the_records(), "").unwrap();
}

impl Start {
    fn refused_with(status: u16) -> Self {
        let start = Self::of_a_computer_that_takes_no_work();
        start.is_answered_by(Reply::of(status, ""));
        start
    }

    fn is_answered_by(&self, reply: Reply) {
        self.session.server.answers_each_list_with(reply);
    }

    fn without_a_key() -> Self {
        let start = Self::of_a_computer_that_takes_no_work();
        fs::remove_file(start.session.computer.key_file()).unwrap();
        start
    }

    fn reaches(&self, address: &str) {
        self.session
            .computer
            .replace_in_the_settings(&self.session.server.address(), address);
    }

    fn has_in_its_settings(&self, entry: &str) {
        self.session
            .computer
            .replace_in_the_settings(r#""take""#, &format!(r#"{entry},"take""#));
    }

    fn folder_of_the_records(&self) -> PathBuf {
        self.session.computer.folder().join("works")
    }

    fn settings_file(&self) -> String {
        self.session.computer.settings_file().display().to_string()
    }

    fn key_file(&self) -> String {
        self.session.computer.key_file().display().to_string()
    }
}
