#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use hivemind::hook_in_the_settings::{self, put_in, take_out};
use hivemind::json::Object;
use hivemind::settings_of_claude_code::{Failure, SettingsFile};

use crate::computer::{Computer, PROGRAM, give, mode_of};
use crate::hook_of_claude_code::{assert_done, entry_with, hook_of, settings_with_the_hook_of};
use crate::runs::{ran_with, shell_on};

const OF_OTHERS: &str = r#"{
  "zeta": 12345678901234567890.10,
  "model": "opus",
  "a key that no documentation names": {
    "small": 1e2,
    "none": null,
    "empty": {},
    "list": [
      -0.0,
      true,
      [],
      "caf\u00e9 \/ \ud83d"
    ]
  },
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "/opt/hivemind",
            "args": [
              "work",
              "take"
            ]
          }
        ]
      }
    ],
    "SessionEnd": [
      {
        "matcher": "logout",
        "hooks": [
          {
            "type": "command",
            "command": "echo three"
          }
        ]
      }
    ],
    "SessionStart": [
      {
        "matcher": "startup",
        "hooks": [
          {
            "command": "echo one",
            "type": "command"
          }
        ]
      },
      {
        "matcher": "resume",
        "hooks": [
          {
            "type": "command",
            "command": "echo two"
          }
        ]
      }
    ]
  },
  "env": {
    "B": "2",
    "A": "1"
  }
}
"#;
const COMMANDS_OF_THE_LAST_ENTRIES: [&str; 2] = ["echo two", "echo three"];

fn with_the_own_entry_after_the_one_of(command: &str, settings: &str) -> String {
    let end = format!("\"{command}\"\n          }}\n        ]\n      }}");
    assert!(settings.contains(&end), "{command}");
    let own = entry_with(&[&hook_of(PROGRAM)]);
    settings.replace(&end, &format!("{end},\n      {own}"))
}

#[test]
fn hooks_of_others() {
    let computer = Computer::with_settings_of_claude_code(OF_OTHERS);

    assert_done(&computer.runs_the_hook_command("add"));

    let with_both = COMMANDS_OF_THE_LAST_ENTRIES
        .iter()
        .fold(OF_OTHERS.to_owned(), |settings, command| {
            with_the_own_entry_after_the_one_of(command, &settings)
        });
    assert_eq!(computer.text_of_the_settings_of_claude_code(), with_both);
    assert_done(&computer.runs_the_hook_command("remove"));
    assert_eq!(computer.text_of_the_settings_of_claude_code(), OF_OTHERS);
}

#[test]
fn a_link_and_a_mode() {
    for mode in [0o644, 0o600, 0o640] {
        let computer = Computer::new();
        let link = computer.settings_of_claude_code();
        let dotfiles = computer.home().join("dotfiles");
        for folder in [&dotfiles, link.parent().unwrap()] {
            fs::create_dir(folder).unwrap();
        }
        let file = dotfiles.join("claude.json");
        fs::write(&file, "{}\n").unwrap();
        give(&file, mode);
        symlink("../dotfiles/claude.json", &link).unwrap();

        for (act, text) in [
            ("add", settings_with_the_hook_of(PROGRAM)),
            ("remove", "{}\n".to_owned()),
        ] {
            let script = format!("umask 022; exec '{PROGRAM}' hook {act}");
            assert_done(&ran_with(&mut shell_on(&computer, &script)));

            assert!(link.is_symlink(), "{act} {mode:o}");
            assert_eq!(fs::read_to_string(&file).unwrap(), text, "{act} {mode:o}");
            assert_eq!(mode_of(&file), mode, "{act}");
        }
    }
}

#[test]
fn a_link_to_a_file_that_is_not_there_yet() {
    let computer = Computer::new();
    let link = computer.settings_of_claude_code();
    fs::create_dir(link.parent().unwrap()).unwrap();
    let file = computer.home().join("dotfiles/claude.json");
    symlink(&file, &link).unwrap();

    assert_done(&computer.runs_the_hook_command("add"));

    assert!(link.is_symlink());
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        settings_with_the_hook_of(PROGRAM)
    );
}

#[test]
fn the_indent() {
    let computer = Computer::with_settings_of_claude_code(
        r#"{"model":"opus","permissions":{"allow":["Read","Edit"]}}"#,
    );

    assert_done(&computer.runs_the_hook_command("add"));

    let text = computer.text_of_the_settings_of_claude_code();
    let start = r#"{
  "model": "opus",
  "permissions": {
    "allow": [
      "Read",
      "Edit"
    ]
  },
  "hooks": {
"#;
    assert!(text.starts_with(start), "{text}");
    let hook = format!(r#"{{"type":"command","command":"{PROGRAM}","args":["hook","run"]}}"#);
    computer.keeps_as_settings_of_claude_code(&format!(
        r#"{{"model":"opus","theme":"dark","hooks":{{"SessionEnd":[{{"hooks":[{hook}]}}]}}}}"#
    ));

    assert_done(&computer.runs_the_hook_command("remove"));

    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        "{\n  \"model\": \"opus\",\n  \"theme\": \"dark\"\n}\n"
    );
}

#[test]
fn a_file_that_needs_no_change_keeps_its_form() {
    let entries = format!(r#"[{{"hooks": [{}]}}]"#, hook_of(PROGRAM));
    let of_another_form =
        format!(r#"{{"hooks": {{"SessionEnd": {entries}, "SessionStart": {entries}}}}}"#);
    let computer = Computer::with_settings_of_claude_code(&of_another_form);

    assert_done(&computer.runs_the_hook_command("add"));

    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        of_another_form
    );
}

fn change_while_another_program_writes(
    computer: &Computer,
    change: impl Fn(&mut Object) -> Result<(), hook_in_the_settings::Failure>,
) -> Result<(), Failure> {
    let file = computer.settings_of_claude_code();
    SettingsFile::in_the_folder(file.parent().unwrap()).change(|settings| {
        let text = computer.text_of_the_settings_of_claude_code();
        if !text.contains("theme") {
            let with_the_theme = text.replacen('{', r#"{"theme":"dark","#, 1);
            computer.keeps_as_settings_of_claude_code(&with_the_theme);
        }
        change(settings)
    })
}

#[test]
fn the_file_changes_meanwhile() {
    let hivemind = Path::new(PROGRAM);
    let computer = Computer::with_settings_of_claude_code(r#"{"model":"opus"}"#);

    change_while_another_program_writes(&computer, |settings| put_in(settings, hivemind)).unwrap();

    let with_the_hook = computer.text_of_the_settings_of_claude_code();
    for part in [r#""theme": "dark""#, r#""model": "opus""#, PROGRAM] {
        assert!(with_the_hook.contains(part), "{part}: {with_the_hook}");
    }
    let without_the_theme = with_the_hook.replace("  \"theme\": \"dark\",\n", "");
    computer.keeps_as_settings_of_claude_code(&without_the_theme);

    change_while_another_program_writes(&computer, |settings| take_out(settings, hivemind))
        .unwrap();

    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        "{\n  \"theme\": \"dark\",\n  \"model\": \"opus\"\n}\n"
    );
}
