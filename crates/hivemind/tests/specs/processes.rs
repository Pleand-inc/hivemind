#![cfg(test)]

use std::fmt::Display;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const LONGEST_WAIT: Duration = Duration::from_secs(50);

fn output_of(command: &mut Command) -> String {
    String::from_utf8(command.output().unwrap().stdout).unwrap()
}

pub fn wait_for<T>(what: &str, find: impl Fn() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = find() {
            return found;
        }
        assert!(start.elapsed() < LONGEST_WAIT, "{what} did not come");
        thread::sleep(Duration::from_millis(20));
    }
}

pub fn wait_until(what: &str, holds: impl Fn() -> bool) {
    wait_for(what, || holds().then_some(()));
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

pub fn end_what_is_left_of(processes: &[String]) {
    if !processes.is_empty() {
        Command::new("kill")
            .arg("-9")
            .args(processes)
            .stderr(Stdio::null())
            .status()
            .unwrap();
    }
}

pub fn those_that_sleep_of(processes: &[String]) -> Vec<String> {
    processes
        .iter()
        .filter(|process| {
            output_of(Command::new("ps").args(["-o", "comm=", "-p", process]))
                .trim()
                .ends_with("sleep")
        })
        .cloned()
        .collect()
}

pub fn processes_with_the_file(file: &Path) -> Vec<String> {
    if file.exists() {
        output_of(Command::new("lsof").arg("-t").arg(file))
            .lines()
            .map(str::to_owned)
            .collect()
    } else {
        Vec::new()
    }
}

pub fn children_of(process: u32) -> String {
    let output = Command::new("pgrep")
        .args(["-P", &process.to_string()])
        .output()
        .unwrap();
    assert!(matches!(output.status.code(), Some(0 | 1)));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

pub fn sockets_of(process: impl Display) -> String {
    output_of(Command::new("lsof").args(["-nP", "-a", "-i", "-p", &process.to_string()]))
}

pub fn terminal_of(process: &str) -> String {
    output_of(Command::new("ps").args(["-o", "tty=", "-p", process]))
        .trim()
        .to_owned()
}

pub fn variables_of(process: &str) -> Vec<String> {
    output_of(Command::new("ps").args(["eww", "-o", "command=", "-p", process]))
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

fn names_of_the_files_of(process: &str, kinds: &str) -> Vec<String> {
    output_of(Command::new("lsof").args(["-nP", "-Fn", "-a", "-d", kinds, "-p", process]))
        .lines()
        .filter_map(|line| line.strip_prefix('n').map(str::to_owned))
        .collect()
}

pub fn folder_of(process: &str) -> String {
    names_of_the_files_of(process, "cwd").concat()
}

pub fn names_of_the_open_files_of(process: &str) -> Vec<String> {
    names_of_the_files_of(process, "0-255")
}

pub fn numbers_of_the_open_files_of(process: &str) -> Vec<u32> {
    output_of(Command::new("lsof").args(["-nP", "-Ff", "-a", "-p", process]))
        .lines()
        .filter_map(|line| line.strip_prefix('f')?.parse().ok())
        .collect()
}
