#![cfg(test)]

mod at_most_50;
mod at_the_terminal;
mod commands;
mod gone;
mod kept;
mod key;
mod not_passed_on;
mod opened;
mod other_events;
mod passed_on;
mod processes;
mod read_afterwards;
mod starts_again;
mod stays;
mod told;
mod turned_off;
mod without_a_note;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::companions::{OpenSession, hook_on};
use crate::computer::Computer;
use crate::hook_of_claude_code::said_at_a_start;
use crate::leaving_a_session::assert_ends_without_a_word;
use crate::runs::{Ran, Started, start_with};
use crate::server::{Reply, TestServer};
use crate::session_on_the_record::{
    EMPTY_LIST, S, VARIABLE_OF_THE_SESSION, computer_of_the_record_at,
};

pub const R: &str = "1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15";
pub const U: &str = "5e8a3b1d-72c4-4d09-b6f3-0a9c8d7e6f21";
pub const FURTHER: &str = "8b7a6c5d-1e2f-4a3b-9c4d-5e6f7a8b9c0d";
pub const HOLDS_MOVE_THE_BUTTON: &str =
    r#"{"yours":[{"name":"move-the-button"}],"others":[],"free":[]}"#;
const HOLDS_PAINT_THE_DOOR: &str = r#"{"yours":[{"name":"paint-the-door"}],"others":[],"free":[]}"#;
const TAKES_IT_OVER: [&str; 4] = [
    "hivemind work list",
    "hivemind work claim",
    "--said",
    "When the person asks here",
];
pub const NOT_PASSED_ON: &str = "were not passed on";
pub const NOT_KNOWN: &str = "it is not known whether";

pub struct Window {
    pub server: TestServer,
    pub computer: Computer,
    pub open: OpenSession,
}

pub fn followed(later: &str, earlier: &[&str]) -> String {
    format!(r#"PATCH /sessions/{later} {{"earlier":{earlier:?}}}"#).replace(", ", ",")
}

pub fn asked_for_the_works_of(session: &str) -> String {
    format!("GET /works?session={session} ")
}

pub fn passed_on() -> Reply {
    Reply::of(200, HOLDS_MOVE_THE_BUTTON)
}

fn input_of(event: &str, session: &str) -> String {
    format!(
        r#"{{"session_id":"{session}","transcript_path":"/Users/ada/.claude/projects/engine/{session}.jsonl","cwd":"/Users/ada/engine",{event}}}"#
    )
}

pub fn cleared(session: &str, hook: &mut Command) -> Ran {
    let input = input_of(
        r#""hook_event_name":"SessionEnd","reason":"clear""#,
        session,
    );
    start_with(&input, hook.env(VARIABLE_OF_THE_SESSION, session)).ended()
}

pub fn beginning_with(source: &str, session: &str, hook: &mut Command) -> Started {
    let input = input_of(
        &format!(r#""hook_event_name":"SessionStart"{source}"#),
        session,
    );
    start_with(&input, hook.env(VARIABLE_OF_THE_SESSION, session))
}

pub fn beginning_after_a_clear(session: &str, hook: &mut Command) -> Started {
    beginning_with(r#","source":"clear""#, session, hook)
}

pub fn reminder_of(hook: &Ran) -> String {
    said_at_a_start(hook).to_the_session.unwrap()
}

pub fn sessions_of_a_window(count: usize) -> Vec<String> {
    (1..=count)
        .map(|number| format!("{number:08x}-ce5c-4a33-83f4-94fa9bf3be6f"))
        .collect()
}

pub fn first_line_of(reminder: &str) -> &str {
    reminder.lines().next().unwrap()
}

impl Window {
    fn at(server: TestServer) -> Self {
        let computer = computer_of_the_record_at(&server.address());
        computer.takes_no_work();
        Self {
            computer,
            open: OpenSession::new(),
            server,
        }
    }

    pub fn answered_with(followings: Vec<Reply>) -> Self {
        let window = Self::at(TestServer::that_goes_on_after(followings));
        window
            .server
            .answers_each_list_with(Reply::of(200, EMPTY_LIST));
        window
    }

    pub fn hook(&self) -> Command {
        hook_on(&self.computer, &self.open.process)
    }

    pub fn is_cleared_of(&self, session: &str) {
        assert_ends_without_a_word(&cleared(session, &mut self.hook()));
    }

    pub fn starts_after_a_clear(&self, session: &str) -> Started {
        beginning_after_a_clear(session, &mut self.hook())
    }

    pub fn begins_after_a_clear(&self, session: &str) -> Ran {
        self.starts_after_a_clear(session).ended()
    }

    pub fn reminder_after_a_clear(&self, session: &str) -> String {
        reminder_of(&self.begins_after_a_clear(session))
    }

    fn reminder_of_r_after_s(&self) -> String {
        self.is_cleared_of(S);
        self.reminder_after_a_clear(R)
    }

    fn arrivals(&self) -> Vec<String> {
        self.server.arrivals_since_the_last_look()
    }

    pub fn folder_of_the_notes(&self) -> PathBuf {
        self.computer.folder().join("cleared")
    }

    pub fn bytes_of_the_notes(&self) -> Vec<Vec<u8>> {
        self.notes()
            .iter()
            .map(|name| fs::read(self.folder_of_the_notes().join(name)).unwrap())
            .collect()
    }

    fn notes(&self) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.folder_of_the_notes())
            .map_or_else(|_| Vec::new(), |entries| entries.flatten().collect())
            .iter()
            .map(|entry| entry.file_name().into_string().unwrap())
            .collect();
        names.sort_unstable();
        names
    }

    pub fn has_a_note_of(&self, session: &str) -> bool {
        self.notes().iter().any(|name| name.ends_with(session))
    }

    pub fn sessions_that_the_next_names(&self) -> Vec<String> {
        self.arrivals();
        self.begins_after_a_clear(U);
        sessions_named_in(&self.arrivals())
    }
}

pub fn sessions_named_in(arrivals: &[String]) -> Vec<String> {
    let mut followings = arrivals.iter().filter_map(|said| {
        let (_, earlier) = said.split_once(" {\"earlier\":")?;
        Some(serde_json::from_str::<Vec<String>>(earlier.strip_suffix('}')?).unwrap())
    });
    let named = followings.next().unwrap_or_default();
    assert_eq!(followings.next(), None, "{arrivals:?}");
    named
}
