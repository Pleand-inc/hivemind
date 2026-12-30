#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;
use std::os::unix::process::CommandExt;
use std::path::Path;

use tempfile::TempDir;

use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::{
    COMMAND_OF_SOMEBODY_ELSE, END, START, assert_done, entry_with, hook_command_of, hook_of,
    settings_with_the_events, settings_with_the_hook_of,
};
use crate::runs::{copy_of_hivemind_in, ran_with};

fn assert_that_the_hook_names(hivemind: &Path, computer: &Computer) {
    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        settings_with_the_hook_of(hivemind.to_str().unwrap())
    );
}

#[test]
fn no_settings_file() {
    for has_the_folder in [false, true] {
        let computer = Computer::new();
        let file = computer.settings_of_claude_code();
        if has_the_folder {
            fs::create_dir(file.parent().unwrap()).unwrap();
        }

        let ran = computer.runs_the_hook_command("add");

        assert_done(&ran);
        assert_that_the_hook_names(Path::new(PROGRAM), &computer);
        for part in [
            file.to_str().unwrap(),
            "begin from now on",
            "take work",
            "are told the works that they hold",
            "server learns of each whether it works or waits",
            "leaves at the prompt are let go of",
        ] {
            assert!(ran.output.contains(part), "{part}: {}", ran.output);
        }
    }
}

#[test]
fn the_hook_of_an_earlier_version() {
    let own = entry_with(&[&hook_of(PROGRAM)]);
    let of_others = entry_with(&[COMMAND_OF_SOMEBODY_ELSE]);
    let at_a_start = [of_others.as_str(), &own, &of_others];
    let before = settings_with_the_events(&[(START, &at_a_start)]);
    let computer = Computer::with_settings_of_claude_code(&before);

    assert_done(&computer.runs_the_hook_command("add"));

    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        settings_with_the_events(&[(START, &at_a_start), (END, &[&own])])
    );
}

#[test]
fn another_folder_of_claude_code() {
    let computer = Computer::new();
    let folder = computer.home().join("srv/claude");
    let mut command = hook_command_of(Path::new(PROGRAM), &computer, "add");

    let ran = ran_with(command.env("CLAUDE_CONFIG_DIR", &folder));

    assert_done(&ran);
    let file = folder.join("settings.json");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        settings_with_the_hook_of(PROGRAM)
    );
    assert!(!computer.settings_of_claude_code().exists());
    let named = file.to_str().unwrap();
    assert!(ran.output.contains(named), "{}", ran.output);
}

#[test]
fn a_program_that_was_named_without_its_path() {
    let around = TempDir::new().unwrap();
    let folder = around.path().canonicalize().unwrap();
    let hivemind = copy_of_hivemind_in(&folder);
    let of_a_note = folder.join("notes");
    fs::create_dir(&of_a_note).unwrap();
    fs::write(of_a_note.join("hivemind"), "a note").unwrap();
    let path = format!("{}:{}", of_a_note.display(), folder.display());

    for (word, path) in [
        ("./hivemind", "/bin"),
        ("hivemind", path.as_str()),
        ("hivemind", ""),
    ] {
        let computer = Computer::new();
        let mut command = hook_command_of(&hivemind, &computer, "add");
        command.arg0(word).current_dir(&folder).env("PATH", path);

        assert_done(&ran_with(&mut command));

        assert_that_the_hook_names(&hivemind, &computer);
    }
}

#[test]
fn a_link_to_the_program() {
    let around = TempDir::new().unwrap();
    let version = around.path().join("hivemind-1.2");
    let links = around.path().join("bin");
    for folder in [&version, &links] {
        fs::create_dir(folder).unwrap();
    }
    let link = links.join("hivemind");
    symlink(copy_of_hivemind_in(&version), &link).unwrap();

    for (word, path) in [
        ("hivemind", links.to_str().unwrap()),
        (link.to_str().unwrap(), "/bin"),
    ] {
        let computer = Computer::new();
        let mut command = hook_command_of(&link, &computer, "add");
        command.arg0(word).env("PATH", path);

        assert_done(&ran_with(&mut command));

        assert_that_the_hook_names(&link, &computer);
    }
}

#[test]
fn a_word_that_names_no_program() {
    let computer = Computer::new();
    let mut command = hook_command_of(Path::new(PROGRAM), &computer, "add");

    assert_done(&ran_with(command.arg0("no-such-program")));

    assert_that_the_hook_names(Path::new(PROGRAM), &computer);
}
