#![cfg(test)]

use std::path::Path;

use crate::agent::copy_a_program;
use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::{
    assert_done, entry_with, hook_command_of, hook_of, settings_with_the_entries,
    settings_with_the_hook_of,
};
use crate::runs::ran_with;

const OF_SOMEBODY_ELSE: &str = r#"{
        "matcher": "startup",
        "hooks": [
          {
            "type": "command",
            "command": "/usr/bin/true"
          }
        ]
      }"#;

#[test]
fn the_command_runs_twice() {
    let computer = Computer::new();

    for _ in 0..2 {
        assert_done(&computer.runs_the_hook_command("add"));

        assert_eq!(
            computer.text_of_the_settings_of_claude_code(),
            settings_with_the_hook_of(PROGRAM)
        );
    }
}

#[test]
fn the_program_was_moved() {
    let between_two_of_others = |hivemind| {
        settings_with_the_entries(&[
            OF_SOMEBODY_ELSE,
            &entry_with(&[&hook_of(hivemind)]),
            OF_SOMEBODY_ELSE,
        ])
    };
    let computer =
        Computer::with_settings_of_claude_code(&between_two_of_others("/usr/old/hivemind"));

    assert_done(&computer.runs_the_hook_command("add"));

    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        between_two_of_others(PROGRAM)
    );
}

#[test]
fn another_name_and_two_hooks() {
    let computer = Computer::with_settings_of_claude_code(&settings_with_the_entries(&[
        &entry_with(&[&hook_of("/usr/old/hivemind-1.1")]),
        &entry_with(&[&hook_of("/usr/old/hivemind")]),
    ]));
    let hm = computer.home().join("hm");
    copy_a_program(Path::new(PROGRAM), &hm);

    for _ in 0..2 {
        assert_done(&ran_with(&mut hook_command_of(&hm, &computer, "add")));

        assert_eq!(
            computer.text_of_the_settings_of_claude_code(),
            settings_with_the_hook_of(hm.to_str().unwrap())
        );
    }
    assert_done(&ran_with(&mut hook_command_of(&hm, &computer, "remove")));

    assert_eq!(computer.text_of_the_settings_of_claude_code(), "{}\n");
}

#[test]
fn a_hook_with_one_of_the_two_marks_is_one_of_somebody_else() {
    let of_others = settings_with_the_entries(&[
        &entry_with(&[&hook_of("/opt/hivemind/bin/other")]),
        &entry_with(&[&hook_of(PROGRAM).replace("\"run\"", "\"tidy\"")]),
        &entry_with(&[r#"{
            "type": "command",
            "command": "hivemind hook run"
          }"#]),
    ]);
    let computer = Computer::with_settings_of_claude_code(&of_others);

    assert_done(&computer.runs_the_hook_command("remove"));

    assert_eq!(computer.text_of_the_settings_of_claude_code(), of_others);
}
