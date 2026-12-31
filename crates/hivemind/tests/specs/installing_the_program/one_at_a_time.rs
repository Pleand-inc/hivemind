#![cfg(test)]

use std::fs;
use std::process::{Child, Stdio};

use crate::computer::Computer;
use crate::installing_the_program::{Origin, SUMS, names_in};
use crate::processes::{output_before_the_longest_wait, wait_until};

const HELD_BACK: &str = "SHA256SUMS.held-back";

fn waits_for_its_download(version: &str, origin: &Origin, computer: &Computer) -> Child {
    fs::write(origin.served(version, HELD_BACK), "").unwrap();
    let installation = origin
        .installation_with(version, computer)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let address = format!("download/v{version}/{SUMS}");
    wait_until("the request for the checksums", || {
        origin.asked().contains(&address)
    });
    installation
}

#[test]
fn two_installations_at_the_same_time() {
    let origin = Origin::of_each(["0.4.9", "0.5.0", "0.6.0", "0.7.0"]);
    let computer = Computer::new();
    origin.installs("0.4.9", &computer);
    origin.installs("0.5.0", &computer);
    let first = waits_for_its_download("0.6.0", &origin, &computer);
    let before = computer.local_as_it_is();
    origin.forgets_what_was_asked();

    let refusal = origin.tries_to_install("0.7.0", &computer).refusal();

    assert_eq!(origin.asked(), "");
    assert_eq!(computer.local_as_it_is(), before);
    let mark = computer.own_folder_of_the_program().join("installing");
    assert!(mark.is_symlink());
    for part in [
        "another installation runs",
        &format!("When none runs, delete the file {}", mark.display()),
    ] {
        assert!(refusal.contains(part), "{refusal}");
    }
    fs::remove_file(origin.served("0.6.0", HELD_BACK)).unwrap();
    let first = output_before_the_longest_wait(first);
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(computer.version_at_the_place(), "hivemind 0.6.0\n");
}

#[test]
fn an_installation_that_was_killed() {
    let origin = Origin::of_each(["0.6.0", "0.7.0"]);
    let computer = Computer::new();
    let mut killed = waits_for_its_download("0.6.0", &origin, &computer);
    killed.kill().unwrap();
    killed.wait().unwrap();

    origin.installs("0.7.0", &computer);

    assert_eq!(
        names_in(&computer.own_folder_of_the_program()),
        ["versions"]
    );
    assert_eq!(computer.versions(), ["0.7.0"]);
    assert_eq!(names_in(&computer.folder_of_the_place()), ["hivemind"]);
}
