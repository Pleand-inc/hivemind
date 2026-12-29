#![cfg(test)]

use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::{
    assert_done, entry_with, hook_of, settings_with_the_entries, settings_with_the_hook_of,
};

const OF_SOMEBODY_ELSE: &str = r#"{
            "type": "command",
            "command": "/usr/bin/true"
          }"#;

#[test]
fn the_hook_stands_alone() {
    let own = hook_of(PROGRAM);
    let empty = "{}\n".to_owned();
    for (before, after) in [
        (settings_with_the_hook_of(PROGRAM), empty.clone()),
        (
            settings_with_the_entries(&[&entry_with(&[&own]), &entry_with(&[&own])]),
            empty,
        ),
        (
            settings_with_the_entries(&[&entry_with(&[OF_SOMEBODY_ELSE, &own])]),
            settings_with_the_entries(&[&entry_with(&[OF_SOMEBODY_ELSE])]),
        ),
    ] {
        let computer = Computer::with_settings_of_claude_code(&before);

        assert_done(&computer.runs_the_hook_command("remove"));

        assert_eq!(computer.text_of_the_settings_of_claude_code(), after);
    }
}

#[test]
fn a_hook_at_another_event() {
    let computer = Computer::with_settings_of_claude_code(
        &settings_with_the_hook_of(PROGRAM).replace("SessionStart", "Stop"),
    );

    assert_done(&computer.runs_the_hook_command("add"));

    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        settings_with_the_hook_of(PROGRAM)
    );
}

#[test]
fn no_hook_is_there() {
    let computer = Computer::new();
    assert_done(&computer.runs_the_hook_command("remove"));
    let file = computer.settings_of_claude_code();
    assert!(!file.parent().unwrap().exists());

    for text in [r#"{"model":"opus"}"#, r#"{"hooks":{"SessionStart":[]}}"#] {
        let computer = Computer::with_settings_of_claude_code(text);

        assert_done(&computer.runs_the_hook_command("remove"));

        assert_eq!(computer.text_of_the_settings_of_claude_code(), text);
    }
}
