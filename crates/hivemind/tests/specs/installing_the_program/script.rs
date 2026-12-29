#![cfg(test)]

use std::fs;
use std::process::Command;

use crate::computer::{Computer, mode_of, text_of};
use crate::installing_the_program::{AMD64, ARM64, NOTICES, Origin, notices_of};
use crate::repository::text_of_the_file;

const VERSION: &str = "0.1.0";

fn program_of(archive: &str, origin: &Origin) -> Vec<u8> {
    let unpacked = Command::new("tar")
        .arg("-xzOf")
        .arg(origin.served(VERSION, archive))
        .arg("hivemind")
        .output()
        .unwrap();
    assert!(unpacked.status.success(), "{}", text_of(&unpacked));
    unpacked.stdout
}

fn installed_with_a_umask_that_closes_files(origin: &Origin, computer: &Computer) {
    let mut command = Command::new("sh");
    let installed = command
        .args(["-c", "umask 077; exec sh \"$0\""])
        .arg(origin.served(VERSION, "install.sh"))
        .env_clear()
        .env("HOME", computer.home())
        .env("PATH", origin.path_for(computer))
        .output()
        .unwrap();
    assert_eq!(installed.status.code(), Some(0), "{}", text_of(&installed));
}

#[test]
fn each_processor() {
    let origin = Origin::of(VERSION);
    assert_ne!(program_of(AMD64, &origin), program_of(ARM64, &origin));
    for (processor, archive) in [("x86_64", AMD64), ("aarch64", ARM64), ("arm64", ARM64)] {
        let computer = Computer::new();
        origin.is_asked_by("Linux", processor);

        origin.installs(VERSION, &computer);

        assert_eq!(mode_of(&computer.place()), 0o755, "{processor}");
        assert_eq!(
            fs::read(computer.place()).unwrap(),
            program_of(archive, &origin),
            "{processor}"
        );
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
    let origin = Origin::of(VERSION);
    let computer = Computer::new();

    installed_with_a_umask_that_closes_files(&origin, &computer);

    let folder = computer.folder_of_the_notices();
    let names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, [NOTICES]);
    let notices = computer.place_of_the_notices();
    assert_eq!(mode_of(&notices), 0o644);
    assert_eq!(fs::read_to_string(notices).unwrap(), notices_of(VERSION));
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
    assert!(!text_of_the_file("release/install.sh").contains("sudo"));
}

#[test]
fn a_newer_release_is_there() {
    let origin = Origin::of(VERSION);
    origin.releases("0.2.0", "#!/bin/sh\necho 'hivemind 0.2.0'");
    fs::create_dir(origin.path("served/latest")).unwrap();
    std::os::unix::fs::symlink(
        origin.served("0.2.0", ""),
        origin.path("served/latest/download"),
    )
    .unwrap();
    let computer = Computer::new();

    origin.installs(VERSION, &computer);

    assert_eq!(computer.version_at_the_place(), "hivemind 0.1.0\n");
    let asked = origin.asked();
    assert_eq!(asked.lines().count(), 2, "{asked}");
    for address in asked.lines() {
        assert!(address.contains("/releases/download/v0.1.0/"), "{address}");
    }
}

#[test]
fn the_script_in_a_release() {
    let origin = Origin::of(VERSION);

    let released = fs::read_to_string(origin.served(VERSION, "install.sh")).unwrap();

    let written = text_of_the_file("release/install.sh");
    let (before, after) = written.split_once("@VERSION@").unwrap();
    assert!(!after.contains("@VERSION@"));
    assert_eq!(released, format!("{before}{VERSION}{after}"));
}
