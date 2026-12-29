use std::ffi::OsStr;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::entry_of_a_hook::{Entry, Hook};
use crate::identifier::Identifier;
use crate::settings::Program;

const CLAUDE_CODE: &str = "claude";
const SETTINGS: &str = "--settings";
const SECONDS_OF_A_QUESTION: u64 = 86_400;
const SECONDS_AFTER_A_CALL: u64 = 10;

#[derive(Debug)]
pub enum NoHooks {
    AnotherProgram(String),
    SettingsOfThePerson,
    PathIsNoText(PathBuf),
}

impl fmt::Display for NoHooks {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AnotherProgram(name) => write!(
                formatter,
                "\"agent\" names the program {name:?}, and hivemind gives its hooks to {CLAUDE_CODE:?} alone."
            ),
            Self::SettingsOfThePerson => write!(
                formatter,
                "\"agent\" holds {SETTINGS:?}, and Claude Code takes one {SETTINGS:?} alone."
            ),
            Self::PathIsNoText(path) => write!(
                formatter,
                "The path of hivemind {} cannot stand in the hooks, because it is no text in UTF-8.",
                path.display()
            ),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct Events {
    permission_request: [Entry; 1],
    post_tool_use: [Entry; 1],
    post_tool_use_failure: [Entry; 1],
}

#[derive(Serialize)]
struct Settings {
    hooks: Events,
}

pub struct HooksOfASession {
    hivemind: String,
}

fn gives_settings(argument: &str) -> bool {
    argument
        .strip_prefix(SETTINGS)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('='))
}

impl HooksOfASession {
    pub fn that_can_be_given_to(agent: &Program, hivemind: &Path) -> Result<Self, NoHooks> {
        if Path::new(&agent.name).file_name() != Some(OsStr::new(CLAUDE_CODE)) {
            return Err(NoHooks::AnotherProgram(agent.name.clone()));
        }
        if agent.arguments.iter().any(|word| gives_settings(word)) {
            return Err(NoHooks::SettingsOfThePerson);
        }
        hivemind
            .to_str()
            .map(|hivemind| Self {
                hivemind: hivemind.to_owned(),
            })
            .ok_or_else(|| NoHooks::PathIsNoText(hivemind.to_owned()))
    }

    fn entry(&self, arguments: [&str; 3], seconds: u64) -> [Entry; 1] {
        [Entry::with(Hook::that_runs(
            &self.hivemind,
            &arguments,
            seconds,
        ))]
    }

    pub fn arguments_for(&self, id: &Identifier) -> Result<[String; 2], serde_json::Error> {
        let after_a_call = || self.entry(["question", "settle", id.text()], SECONDS_AFTER_A_CALL);
        let settings = Settings {
            hooks: Events {
                permission_request: self
                    .entry(["question", "ask", id.text()], SECONDS_OF_A_QUESTION),
                post_tool_use: after_a_call(),
                post_tool_use_failure: after_a_call(),
            },
        };
        Ok([SETTINGS.to_owned(), serde_json::to_string(&settings)?])
    }
}
