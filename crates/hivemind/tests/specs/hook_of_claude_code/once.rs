#![cfg(test)]

use std::path::Path;

use crate::agent::copy_a_program;
use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::{
    COMMAND_OF_SOMEBODY_ELSE, START, assert_done, entry_with, hook_command_of, hook_of,
    settings_with_the_events, settings_with_the_hook_of, settings_with_under_each_event,
};
use crate::runs::ran_with;

fn entry_behind_the_matcher(matcher: &str, hooks: &[&str]) -> String {
    let start = format!("{{\n        \"matcher\": \"{matcher}\",");
    entry_with(hooks).replacen('{', &start, 1)
}

fn entry_of_somebody_else() -> String {
    entry_behind_the_matcher("startup", &[COMMAND_OF_SOMEBODY_ELSE])
}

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
    let of_others = entry_of_somebody_else();
    let between_two_of_others = |hivemind| {
        settings_with_under_each_event(&[
            &of_others,
            &entry_with(&[&hook_of(hivemind)]),
            &of_others,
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
    let of_others = entry_of_somebody_else();
    let computer = Computer::with_settings_of_claude_code(&settings_with_under_each_event(&[
        &entry_with(&[&hook_of("/usr/old/hivemind-1.1")]),
        &of_others,
        &entry_with(&[&hook_of("/usr/old/hivemind")]),
    ]));
    let hm = computer.home().join("hm");
    copy_a_program(Path::new(PROGRAM), &hm);
    let own = entry_with(&[&hook_of(hm.to_str().unwrap())]);

    for _ in 0..2 {
        assert_done(&ran_with(&mut hook_command_of(&hm, &computer, "add")));

        assert_eq!(
            computer.text_of_the_settings_of_claude_code(),
            settings_with_under_each_event(&[&own, &of_others])
        );
    }
    assert_done(&ran_with(&mut hook_command_of(&hm, &computer, "remove")));

    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        settings_with_under_each_event(&[&of_others])
    );
}

#[test]
fn the_hook_stands_behind_a_matcher() {
    let of_an_older_path = hook_of("/usr/old/hivemind");
    let beside_a_command =
        entry_behind_the_matcher("clear", &[COMMAND_OF_SOMEBODY_ELSE, &of_an_older_path]);
    let the_command_alone = entry_behind_the_matcher("clear", &[COMMAND_OF_SOMEBODY_ELSE]);
    let alone = entry_behind_the_matcher("clear", &[&of_an_older_path]);
    let without_a_matcher = entry_with(&[&of_an_older_path]);
    let own = entry_with(&[&hook_of(PROGRAM)]);
    for (before, after) in [
        (
            vec![beside_a_command.as_str()],
            vec![the_command_alone.as_str(), &own],
        ),
        (vec![&alone], vec![&own]),
        (vec![&alone, &without_a_matcher], vec![&own]),
    ] {
        let before = settings_with_under_each_event(&before);
        let computer = Computer::with_settings_of_claude_code(&before);

        assert_done(&computer.runs_the_hook_command("add"));

        assert_eq!(
            computer.text_of_the_settings_of_claude_code(),
            settings_with_under_each_event(&after)
        );
    }
}

#[test]
fn hooks_that_only_look_like_one() {
    let of_others = [
        entry_with(&[&hook_of("/opt/hivemind/bin/other")]),
        entry_with(&[&hook_of(PROGRAM).replace("\"run\"", "\"show\"")]),
        entry_with(&[r#"{
            "type": "command",
            "command": "hivemind hook run"
          }"#]),
    ];
    let [another_program, other_arguments, one_text] = of_others.each_ref().map(String::as_str);
    let before = settings_with_under_each_event(&[another_program, other_arguments, one_text]);
    let computer = Computer::with_settings_of_claude_code(&before);

    assert_done(&computer.runs_the_hook_command("add"));

    let own = entry_with(&[&hook_of(PROGRAM)]);
    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        settings_with_under_each_event(&[another_program, other_arguments, one_text, &own])
    );
    assert_done(&computer.runs_the_hook_command("remove"));
    assert_eq!(computer.text_of_the_settings_of_claude_code(), before);
}

#[test]
fn the_hook_stands_under_another_event() {
    let own = entry_with(&[&hook_of(PROGRAM)]);
    for before in [
        settings_with_the_events(&[("Stop", &[&own])]),
        settings_with_the_events(&[("Stop", &[&own]), (START, &[&own])]),
    ] {
        let computer = Computer::with_settings_of_claude_code(&before);

        assert_done(&computer.runs_the_hook_command("add"));

        assert_eq!(
            computer.text_of_the_settings_of_claude_code(),
            settings_with_the_hook_of(PROGRAM)
        );
    }
}
