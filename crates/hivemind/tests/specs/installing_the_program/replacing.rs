#![cfg(test)]

use std::path::Path;
use std::process::{Command, Stdio};

use crate::agent::write_a_program;
use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::hook_command_of;
use crate::installing_the_program::{Origin, program_that_says};
use crate::repository::text_of_the_file;
use crate::runs::{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT, ran_with};

const EARLIER: &str = "0.5.0";
const NEWER: &str = "0.6.0";
const PROGRAM_THAT_GOES_ON: &str =
    "#!/bin/sh\n[ \"$1\" = --version ] || exec sleep 60\necho 'hivemind 0.5.0'";
const COMMANDS_THAT_CHANGE_FILES: [&str; 9] = [
    "chmod", "cp", "curl", "install", "ln", "mkdir", "mv", "rm", "tar",
];

fn commands_that_change(named: &str) -> Vec<String> {
    let script = text_of_the_file("release/install.sh");
    assert!(!script.contains(&format!("> {named}")), "{named}");
    script
        .lines()
        .map(str::trim)
        .filter(|line| line.contains(named))
        .filter(|line| {
            line.split(' ')
                .any(|word| COMMANDS_THAT_CHANGE_FILES.contains(&word))
        })
        .map(|line| line.split(" ||").next().unwrap().to_owned())
        .collect()
}

#[test]
fn the_steps_of_the_replacement() {
    let script = text_of_the_file("release/install.sh");
    for line in [
        r#"folder_of_the_new_link="$folder_of_the_place/.hivemind-installing""#,
        r#"place="$folder_of_the_place/hivemind""#,
    ] {
        assert!(script.lines().any(|written| written == line), "{line}");
    }

    let link = r#"ln -s "$folder/hivemind" "$folder_of_the_new_link/hivemind""#;
    let rename = r#"mv -f "$folder_of_the_new_link/hivemind" "$place""#;
    let of_a_file = r#"mv -f "$try/unpacked/$file" "$to/$file""#;
    let of_a_new_folder = r#"mv "$to" "$folder""#;
    let of_a_folder_that_was_not_there = r#"rm -rf "$folder""#;
    for (named, expected) in [
        (r#""$place""#, &[rename][..]),
        (r#""$folder_of_the_place/hivemind""#, &[]),
        (r#""$folder_of_the_new_link/hivemind""#, &[link, rename]),
        (r#""$folder/"#, &[link]),
        (r#""$to/"#, &[of_a_file]),
        (
            r#""$folder""#,
            &[of_a_folder_that_was_not_there, of_a_new_folder],
        ),
    ] {
        assert_eq!(commands_that_change(named), expected, "{named}");
    }
}

#[test]
fn the_program_runs_during_the_update() {
    for is_a_file in [false, true] {
        let origin = Origin::of(NEWER);
        origin.releases(EARLIER, PROGRAM_THAT_GOES_ON);
        let computer = Computer::new();
        if is_a_file {
            computer.has_the_program_of_an_earlier_release(EARLIER);
            write_a_program(&computer.place(), PROGRAM_THAT_GOES_ON);
        } else {
            origin.installs(EARLIER, &computer);
        }
        let mut running = Command::new(computer.place())
            .arg("wait")
            .stdin(Stdio::null())
            .spawn()
            .unwrap();

        origin.installs(NEWER, &computer);

        assert_eq!(running.try_wait().unwrap(), None);
        running.kill().unwrap();
        running.wait().unwrap();
        assert!(computer.place().is_symlink());
        assert_eq!(computer.version_at_the_place(), "hivemind 0.6.0\n");
    }
}

#[test]
fn an_older_release_over_a_newer_one() {
    let origin = Origin::of_each([EARLIER, NEWER]);
    let computer = Computer::new();
    origin.installs(NEWER, &computer);

    origin.installs(EARLIER, &computer);

    assert_eq!(computer.version_at_the_place(), "hivemind 0.5.0\n");
}

#[test]
fn the_hook_after_an_update() {
    let origin = Origin::new();
    let that_adds_a_hook = format!(
        "#!/bin/sh\n[ \"$1\" = --version ] || {HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT}\necho 'hivemind {EARLIER}'"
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
    assert_eq!(computer.version_at_the_place(), "hivemind 0.6.0\n");
}
