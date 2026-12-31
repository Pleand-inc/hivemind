#![cfg(test)]

use std::fs;

use crate::computer::PROGRAM;
use crate::installing_the_program::Installed;
use crate::runs::copy_of_hivemind_in;
use crate::updating_the_program::{FIRST, NEWEST, Updating};

#[test]
fn what_the_command_does_by_itself() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    fs::write(updating.origin.served(NEWEST, "install.sh"), "echo ran\n").unwrap();
    let before = updating.computer.local_as_it_is();

    let said = updating.updates(&[]).done().said();

    assert_eq!(said, "ran\n");
    assert_eq!(updating.computer.local_as_it_is(), before);
    updating.assert_that_no_file_is_left_beside_the_installation();
}

#[test]
fn a_newer_release_is_there() {
    let updating = Updating::after_the_installation_of(&[FIRST]);

    updating.updates(&[]).done();

    assert_eq!(updating.computer.version_at_the_place(), "hivemind 0.7.0\n");
    assert_eq!(updating.computer.versions(), [FIRST, NEWEST]);
}

#[test]
fn the_newest_release_is_in_use() {
    let updating = Updating::after_the_installation_of(&[NEWEST]);
    let before = updating.computer.local_as_it_is();

    let said = updating.updates(&[]).done().said();

    assert!(said.contains("hivemind 0.7.0 is in use already"), "{said}");
    assert_eq!(
        updating.origin.files_asked_for(),
        ["latest/download/install.sh"]
    );
    assert_eq!(updating.computer.local_as_it_is(), before);
}

#[test]
fn a_build_in_another_folder() {
    let updating = Updating::after_the_installation_of(&[]);
    let folder = updating.origin.path("build");
    fs::create_dir(&folder).unwrap();
    let build = copy_of_hivemind_in(&folder);

    let output = updating.command_of(&build, &[]).output().unwrap();

    Installed { output }.done();
    assert_eq!(
        fs::read_link(updating.computer.place()).unwrap(),
        updating.computer.program_of(NEWEST)
    );
    assert!(fs::read(build).unwrap() == fs::read(PROGRAM).unwrap());
}
