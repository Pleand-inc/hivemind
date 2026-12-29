#![cfg(test)]

use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::{
    COMMAND_OF_SOMEBODY_ELSE, END, START, assert_done, entry_with, hook_of,
    settings_with_the_events, settings_with_the_hook_of, settings_with_under_each_event,
};

#[test]
fn the_hook_stands_alone() {
    let own = hook_of(PROGRAM);
    let alone = entry_with(&[&own]);
    let empty = "{}\n";
    for (before, after) in [
        (settings_with_the_hook_of(PROGRAM), empty),
        (settings_with_the_events(&[(START, &[&alone])]), empty),
        (settings_with_the_events(&[(END, &[&alone])]), empty),
        (settings_with_under_each_event(&[&alone, &alone]), empty),
        (
            settings_with_under_each_event(&[&entry_with(&[COMMAND_OF_SOMEBODY_ELSE, &own])]),
            &settings_with_under_each_event(&[&entry_with(&[COMMAND_OF_SOMEBODY_ELSE])]),
        ),
    ] {
        let computer = Computer::with_settings_of_claude_code(&before);

        assert_done(&computer.runs_the_hook_command("remove"));

        assert_eq!(computer.text_of_the_settings_of_claude_code(), after);
    }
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
