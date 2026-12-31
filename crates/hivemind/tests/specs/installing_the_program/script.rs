#![cfg(test)]

use std::fs;
use std::process::Command;

use tempfile::TempDir;

use crate::computer::{Computer, mode_of, text_of};
use crate::installing_the_program::{
    AMD64, ARM64, FOR_MACOS, NOTICES, Origin, names_in, notices_of, program_in, script_of,
};
use crate::releases::writes_the_install_script_of;
use crate::repository::root;

const VERSION: &str = "0.5.0";

fn installed_with_a_umask_that_closes_files(origin: &Origin, computer: &Computer) {
    let mut command = Command::new("sh");
    command
        .args(["-c", "umask 077; exec sh \"$0\""])
        .arg(origin.served(VERSION, "install.sh"));
    let installed = origin.is_reached_by(computer, command).output().unwrap();
    assert_eq!(installed.status.code(), Some(0), "{}", text_of(&installed));
}

fn assert_that_the_folder_holds_the_program_and_its_notices(origin: &Origin) {
    let computer = Computer::new();

    installed_with_a_umask_that_closes_files(origin, &computer);

    let folder = computer.folder_of(VERSION);
    assert_eq!(names_in(&folder), [NOTICES, "hivemind"]);
    let notices = folder.join(NOTICES);
    assert_eq!(mode_of(&notices), 0o644);
    assert_eq!(fs::read_to_string(notices).unwrap(), notices_of(VERSION));
}

#[test]
fn each_processor() {
    let origin = Origin::of(VERSION);
    let programs =
        [AMD64, ARM64, FOR_MACOS].map(|archive| program_in(&origin.served(VERSION, archive)));
    let [amd64, arm64, for_macos] = &programs;
    for (system, processor, expected) in [
        ("Linux", "x86_64", amd64),
        ("Linux", "aarch64", arm64),
        ("Linux", "arm64", arm64),
        ("Darwin", "arm64", for_macos),
        ("Darwin", "x86_64", for_macos),
    ] {
        let computer = Computer::new();
        origin.is_asked_by_macos("26.0", processor);
        origin.is_asked_by(system, processor);

        origin.installs(VERSION, &computer);

        let of = format!("{system} on {processor}");
        let program = fs::read_link(computer.place()).unwrap();
        assert_eq!(program, computer.program_of(VERSION), "{of}");
        assert_eq!(mode_of(&program), 0o755, "{of}");
        assert!(fs::read(&program).unwrap() == *expected, "{of}");
        let others = programs.iter().filter(|other| *other != expected);
        assert_eq!(others.count(), 2, "{of}");
    }
}

#[test]
fn a_home_folder_without_local() {
    let origin = Origin::of(VERSION);
    let computer = Computer::new();
    assert!(!computer.local().exists());

    installed_with_a_umask_that_closes_files(&origin, &computer);

    assert_eq!(mode_of(&computer.place()), 0o755);
}

#[test]
fn the_notices_on_linux() {
    assert_that_the_folder_holds_the_program_and_its_notices(&Origin::of(VERSION));
}

#[test]
fn the_notices_on_macos() {
    let origin = Origin::of(VERSION);
    origin.is_asked_by_macos("26.0", "arm64");

    assert_that_the_folder_holds_the_program_and_its_notices(&origin);
}

#[test]
fn no_rights_of_an_administrator() {
    let origin = Origin::of(VERSION);
    let computer = Computer::new();
    let user = Command::new("id").arg("-u").output().unwrap();
    assert_ne!(user.stdout, b"0\n");

    origin.installs(VERSION, &computer);

    assert!(computer.place().is_file());
    assert!(!origin.path("asked-of-sudo").exists());
}

#[test]
fn a_newer_release_is_there() {
    let origin = Origin::of_each([VERSION, "0.6.0"]);
    origin.has_as_the_latest("0.6.0");
    let computer = Computer::new();

    origin.installs(VERSION, &computer);

    assert_eq!(computer.version_at_the_place(), "hivemind 0.5.0\n");
    assert_eq!(
        origin.files_asked_for(),
        [
            "download/v0.5.0/SHA256SUMS",
            "download/v0.5.0/hivemind-linux-amd64.tar.gz"
        ]
    );
}

#[test]
fn the_script_in_a_release() {
    let folder = TempDir::new().unwrap();
    for below in ["release", "files"] {
        fs::create_dir(folder.path().join(below)).unwrap();
    }
    fs::copy(
        root().join("release/install.sh"),
        folder.path().join("release/install.sh"),
    )
    .unwrap();

    let written = writes_the_install_script_of(VERSION, folder.path());

    assert!(written.status.success(), "{}", text_of(&written));
    let released = fs::read_to_string(folder.path().join("files/install.sh")).unwrap();
    assert_eq!(released, script_of(VERSION));
    assert_eq!(released.matches(VERSION).count(), 1);
}
