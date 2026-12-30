#![cfg(test)]

mod added;
mod again;
mod ended;
mod events;
mod failed;
mod kept;
mod met;
mod not_waited_for;
mod not_waited_for_after_a_clear;
mod once;
mod others;
mod removed;
pub mod shown;
mod signs;
mod started;
mod unread;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::agent::TestAgent;
use crate::companions::OpenSession;
use crate::computer::{Computer, PROGRAM};
use crate::processes::processes_with_the_file;
use crate::runs::{
    HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT, Ran, in_the_environment_of_a_test, ran_with,
};

pub const ATTENDED: &str = "CLAUDE_CODE_SESSION_ATTENDED";
pub const PROCESS: &str = "CLAUDE_PID";
const START: &str = "SessionStart";
const END: &str = "SessionEnd";
const COMMAND_OF_SOMEBODY_ELSE: &str = r#"{
            "type": "command",
            "command": "/usr/bin/true"
          }"#;

pub fn a_hivemind_whose_companion_is_slow(agent: &TestAgent) -> PathBuf {
    let hivemind = agent.folder().join("hivemind");
    agent.write(
        &hivemind,
        &format!(
            r#"if [ "$1" = session ]; then echo $$ | tell began; sleep 5; fi
{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT}"#
        ),
    );
    hivemind
}

fn companions_of(open: &OpenSession, computer: &Computer) -> Vec<String> {
    processes_with_the_file(&computer.lock_of_the_companion_of(&open.process))
}

pub fn one_companion_of(open: &OpenSession, computer: &Computer) -> String {
    let companions = companions_of(open, computer);
    assert_eq!(companions.len(), 1, "{companions:?}");
    companions.concat()
}

pub fn hook_command_of(hivemind: &Path, computer: &Computer, act: &str) -> Command {
    let mut command = Command::new(hivemind);
    command.args(["hook", act]);
    in_the_environment_of_a_test(computer, command)
}

fn hook_of(hivemind: &str) -> String {
    format!(
        r#"{{
            "type": "command",
            "command": "{hivemind}",
            "args": [
              "hook",
              "run"
            ],
            "timeout": 10
          }}"#
    )
}

fn entry_with(hooks: &[&str]) -> String {
    format!(
        r#"{{
        "hooks": [
          {}
        ]
      }}"#,
        hooks.join(",\n          ")
    )
}

fn settings_with_the_events(events: &[(&str, &[&str])]) -> String {
    let events: Vec<_> = events
        .iter()
        .map(|(event, entries)| {
            format!(
                "    \"{event}\": [\n      {}\n    ]",
                entries.join(",\n      ")
            )
        })
        .collect();
    format!("{{\n  \"hooks\": {{\n{}\n  }}\n}}\n", events.join(",\n"))
}

fn settings_with_under_each_event(entries: &[&str]) -> String {
    settings_with_the_events(&[(START, entries), (END, entries)])
}

fn settings_with_the_hook_of(hivemind: &str) -> String {
    settings_with_under_each_event(&[&entry_with(&[&hook_of(hivemind)])])
}

pub fn assert_done(ran: &Ran) {
    assert_eq!(ran.errors(), "");
    assert_eq!(ran.status, Some(0));
}

#[derive(Debug, Default)]
pub struct SaidAtAStart {
    pub to_the_session: Option<String>,
    pub to_the_person: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToldToTheSession {
    #[serde(rename = "hookEventName")]
    event: String,
    #[serde(rename = "additionalContext")]
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjectOfTheHook {
    #[serde(rename = "hookSpecificOutput")]
    for_the_session: Option<ToldToTheSession>,
    #[serde(rename = "systemMessage")]
    for_the_person: Option<String>,
}

pub fn said_at_a_start(hook: &Ran) -> SaidAtAStart {
    assert_done(hook);
    if hook.output.is_empty() {
        return SaidAtAStart::default();
    }
    let object: ObjectOfTheHook = serde_json::from_str(&hook.output).unwrap();
    SaidAtAStart {
        to_the_session: object.for_the_session.map(|told| {
            assert_eq!(told.event, "SessionStart");
            told.text
        }),
        to_the_person: object.for_the_person,
    }
}

pub fn assert_says_that_the_session_takes_no_work(line: &str) {
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("This session takes no work"), "{line}");
}

impl Computer {
    pub fn settings_of_claude_code(&self) -> PathBuf {
        self.home().join(".claude/settings.json")
    }

    pub fn text_of_the_settings_of_claude_code(&self) -> String {
        fs::read_to_string(self.settings_of_claude_code()).unwrap()
    }

    pub fn with_settings_of_claude_code(text: &str) -> Self {
        let computer = Self::new();
        computer.keeps_as_settings_of_claude_code(text);
        computer
    }

    pub fn keeps_as_settings_of_claude_code(&self, text: &str) {
        let file = self.settings_of_claude_code();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    pub fn runs_the_hook_command(&self, act: &str) -> Ran {
        ran_with(&mut hook_command_of(Path::new(PROGRAM), self, act))
    }
}
