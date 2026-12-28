#![cfg(test)]

use std::process::{Child, Command, Output};
use std::thread;
use std::time::{Duration, Instant};

pub const LONGEST_WAIT: Duration = Duration::from_secs(50);

fn output_of(command: &mut Command) -> String {
    String::from_utf8(command.output().unwrap().stdout).unwrap()
}

pub fn wait_until(what: &str, holds: impl Fn() -> bool) {
    let start = Instant::now();
    while !holds() {
        assert!(start.elapsed() < LONGEST_WAIT, "{what} did not come");
        thread::sleep(Duration::from_millis(20));
    }
}

pub fn output_before_the_longest_wait(mut started: Child) -> Output {
    let start = Instant::now();
    while started.try_wait().unwrap().is_none() {
        if start.elapsed() > LONGEST_WAIT {
            started.kill().unwrap();
            started.wait().unwrap();
            panic!("the command waits at the terminal");
        }
        thread::sleep(Duration::from_millis(20));
    }
    started.wait_with_output().unwrap()
}

pub fn is_running(process: &str) -> bool {
    let state = output_of(Command::new("ps").args(["-o", "stat=", "-p", process]));
    !state.trim().is_empty() && !state.trim().starts_with('Z')
}

pub fn kill(process: &str) {
    let status = Command::new("kill").args(["-9", process]).status().unwrap();
    assert!(status.success());
}

pub fn children_of(process: u32) -> String {
    let output = Command::new("pgrep")
        .args(["-P", &process.to_string()])
        .output()
        .unwrap();
    assert!(matches!(output.status.code(), Some(0 | 1)));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

pub fn sockets_of(process: u32) -> String {
    output_of(Command::new("lsof").args(["-nP", "-a", "-i", "-p", &process.to_string()]))
}

pub fn numbers_of_the_open_files_of(process: &str) -> Vec<u32> {
    output_of(Command::new("lsof").args(["-nP", "-Ff", "-a", "-p", process]))
        .lines()
        .filter_map(|line| line.strip_prefix('f')?.parse().ok())
        .collect()
}
