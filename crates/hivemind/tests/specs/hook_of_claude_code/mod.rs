#![cfg(test)]

mod added;
mod ended;
mod kept;
mod once;
mod removed;
mod unread;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::computer::{Computer, PROGRAM};
use crate::runs::{Ran, in_the_environment_of_a_test, ran_with};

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

fn settings_with_the_entries(entries: &[&str]) -> String {
    format!(
        r#"{{
  "hooks": {{
    "SessionStart": [
      {}
    ]
  }}
}}
"#,
        entries.join(",\n      ")
    )
}

fn settings_with_the_hook_of(hivemind: &str) -> String {
    settings_with_the_entries(&[&entry_with(&[&hook_of(hivemind)])])
}

fn assert_done(ran: &Ran) {
    assert_eq!(ran.errors(), "");
    assert_eq!(ran.status, Some(0));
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
