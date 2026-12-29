#![cfg(test)]

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::hook_command_of;
use crate::installing_the_program::{Origin, notices_of, program_that_says};
use crate::repository::text_of_the_file;
use crate::runs::{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT, ran_with};

const EARLIER: &str = "0.1.0";
const NEWER: &str = "0.2.0";

fn origin_of_both() -> Origin {
    let origin = Origin::of(EARLIER);
    origin.releases(NEWER, &program_that_says(NEWER));
    origin
}

#[test]
fn the_steps_of_the_replacement() {
    for (file, new_program) in [
        ("release/install.sh", r#""$try/unpacked/hivemind""#),
        ("release/macos/postinstall", r#""$new_program""#),
    ] {
        let text = text_of_the_file(file);
        let commands_on_the_place: Vec<_> = text
            .lines()
            .map(str::trim)
            .filter(|line| line.contains("$place"))
            .filter(|line| {
                let command = line.split(' ').next().unwrap();
                !["for", "elif", "echo"].contains(&command)
            })
            .collect();
        assert_eq!(
            commands_on_the_place,
            [format!(r#"mv -f {new_program} "$place""#)],
            "{file}"
        );
        let named_as_a_path = text.matches("$folder_of_the_program/hivemind").count();
        assert_eq!(named_as_a_path, 1, "{file}");
    }
    let script = text_of_the_file("release/install.sh");
    assert!(script.contains(r#"try=$(mktemp -d "$folder_of_the_program/.hivemind.XXXXXX")"#));
    let last_step = text_of_the_file("release/macos/postinstall");
    assert!(
        last_step.contains(r#"new_program=$(mktemp "$folder_of_the_program/.hivemind.XXXXXX")"#)
    );
}

#[test]
fn the_program_runs_during_the_update() {
    let origin = Origin::new();
    origin.releases(
        EARLIER,
        "#!/bin/sh\n[ \"$1\" = --version ] || exec sleep 60\necho 'hivemind 0.1.0'",
    );
    origin.releases(NEWER, &program_that_says(NEWER));
    let computer = Computer::new();
    origin.installs(EARLIER, &computer);
    let file = fs::metadata(computer.place()).unwrap().ino();
    let mut running = Command::new(computer.place())
        .arg("wait")
        .stdin(Stdio::null())
        .spawn()
        .unwrap();

    origin.installs(NEWER, &computer);

    assert_eq!(running.try_wait().unwrap(), None);
    running.kill().unwrap();
    running.wait().unwrap();
    assert_ne!(fs::metadata(computer.place()).unwrap().ino(), file);
    assert_eq!(computer.version_at_the_place(), "hivemind 0.2.0\n");
}

#[test]
fn the_notices_of_an_earlier_version() {
    let origin = origin_of_both();
    let computer = Computer::new();
    origin.installs(EARLIER, &computer);

    origin.installs(NEWER, &computer);

    assert_eq!(
        fs::read_to_string(computer.place_of_the_notices()).unwrap(),
        notices_of(NEWER)
    );
}

#[test]
fn an_older_release_over_a_newer_one() {
    let origin = origin_of_both();
    let computer = Computer::new();
    origin.installs(NEWER, &computer);

    origin.installs(EARLIER, &computer);

    assert_eq!(computer.version_at_the_place(), "hivemind 0.1.0\n");
}

#[test]
fn the_hook_after_an_update() {
    let origin = Origin::new();
    let that_adds_a_hook = format!(
        "#!/bin/sh\n[ \"$1\" = --version ] || {HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT}\necho 'hivemind 0.1.0'"
    );
    origin.releases(EARLIER, &that_adds_a_hook);
    origin.releases(NEWER, &program_that_says(NEWER));
    let computer = Computer::new();
    origin.installs(EARLIER, &computer);
    let added = ran_with(&mut hook_command_of(&computer.place(), &computer, "add"));
    assert_eq!(added.status, Some(0), "{}", added.errors());

    origin.installs(NEWER, &computer);

    let shown = ran_with(&mut hook_command_of(Path::new(PROGRAM), &computer, "show"));
    let place = computer.place();
    let line = format!("hook\t{}", place.display());
    assert_eq!(shown.output.lines().next(), Some(line.as_str()));
    assert_eq!(computer.version_at_the_place(), "hivemind 0.2.0\n");
}
