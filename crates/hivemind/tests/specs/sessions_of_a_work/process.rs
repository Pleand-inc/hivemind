#![cfg(test)]

use std::fs;
use std::process::{self, Command};

use hivemind::process::Process;
use hivemind::process_on_linux::{arguments_in, parent_in, process_in};
use tempfile::TempDir;

use crate::companions::OpenSession;
use crate::processes::wait_until;

const AFTER_THE_STATE: &str =
    "1 4711 4711 0 -1 4194560 1 0 0 0 0 0 0 0 20 0 1 0 88172 0 0 18446744073709551615";

fn of_this_test() -> Process {
    Process::with_the_number(process::id()).unwrap()
}

#[test]
fn a_process_that_runs_is_there() {
    assert_eq!(of_this_test(), of_this_test());
    assert!(of_this_test().is_there());
}

#[test]
fn a_process_that_is_paused_is_there() {
    let mut paused = Command::new("sleep").arg("60").spawn().unwrap();
    let process = Process::with_the_number(paused.id()).unwrap();
    let status = Command::new("kill")
        .args(["-STOP", &paused.id().to_string()])
        .status()
        .unwrap();
    assert!(status.success());

    let is_there = process.is_there();

    paused.kill().unwrap();
    paused.wait().unwrap();
    assert!(is_there);
}

#[test]
fn a_process_that_ended_and_that_nobody_collected_is_not_there() {
    let mut ended = Command::new("sleep").arg("60").spawn().unwrap();
    let process = Process::with_the_number(ended.id()).unwrap();
    assert!(process.is_there());

    ended.kill().unwrap();

    wait_until("the end of the process", || !process.is_there());
    ended.wait().unwrap();
}

#[test]
fn a_process_that_began_at_another_moment_is_another_one() {
    let of_another_moment = Process {
        began: of_this_test().began + 1,
        ..of_this_test()
    };
    let of_an_earlier_start_of_the_computer = Process {
        boot: Some("an earlier one".to_owned()),
        ..of_this_test()
    };

    assert!(!of_another_moment.is_there());
    assert!(!of_an_earlier_start_of_the_computer.is_there());
}

#[test]
fn the_arguments_of_a_process_are_read() {
    let words = ["--print", "Say what --sdk-url does", "--sdk-url=x"];
    let mut open = OpenSession::with_the_arguments(&words);

    let arguments = open.process.arguments().unwrap();

    assert!(arguments.ends_with(&words.map(Into::into)));
    open.ends();
    assert_eq!(open.process.arguments(), None);
}

#[test]
fn the_arguments_of_a_process_are_read_from_the_files_of_linux() {
    let processes = TempDir::new().unwrap();
    let folder = processes.path().join("4711");
    fs::create_dir(&folder).unwrap();
    let with_the_line = |line: &str| {
        fs::write(folder.join("cmdline"), line).unwrap();
        arguments_in(processes.path(), 4711)
    };

    assert_eq!(
        with_the_line("claude\0\0Say it\0--sdk-url\0"),
        Some(["claude", "", "Say it", "--sdk-url"].map(Into::into).into())
    );
    assert_eq!(with_the_line(""), None);
    assert_eq!(arguments_in(processes.path(), 4712), None);
}

#[test]
fn a_process_is_read_from_the_files_of_linux() {
    let processes = TempDir::new().unwrap();
    let boot = processes.path().join("sys/kernel/random");
    fs::create_dir_all(&boot).unwrap();
    fs::write(boot.join("boot_id"), "6f1c0a7e-2d3b\n").unwrap();
    let with_the_state = |state: &str| {
        let folder = processes.path().join("4711");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("stat"),
            format!("4711 (a Z) Z (b) {state} {AFTER_THE_STATE}\n"),
        )
        .unwrap();
        process_in(processes.path(), 4711)
    };

    for state in ["R", "S", "D", "T"] {
        assert_eq!(
            with_the_state(state),
            Some(Process {
                number: 4711,
                began: 88172,
                boot: Some("6f1c0a7e-2d3b".to_owned()),
            }),
            "{state}"
        );
    }
    for state in ["Z", "X"] {
        assert_eq!(with_the_state(state), None, "{state}");
    }
    assert_eq!(process_in(processes.path(), 4712), None);
    assert_eq!(parent_in(processes.path(), 4711), Some(1));
    assert_eq!(parent_in(processes.path(), 4712), None);
}

#[test]
fn the_parent_of_a_process_is_the_one_that_started_it() {
    let mut open = OpenSession::new();

    assert_eq!(open.process.parent(), Some(of_this_test()));

    open.ends();
    assert_eq!(open.process.parent(), None);
}
