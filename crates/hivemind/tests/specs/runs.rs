#![cfg(test)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use tempfile::NamedTempFile;

use crate::agent::{TestAgent, copy_a_program};
use crate::computer::{Computer, PROGRAM};
use crate::server::TestServer;
use crate::work::KEY;

pub const PATH: &str = "/usr/bin:/bin";
pub const SHELL_THAT_OPENS_FILES_BEYOND_9: &str = "/bin/bash";
pub const HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT: &str = concat!(
    r#"exec /bin/bash -c 'exec -a "$0" "$@"' "$0" '"#,
    env!("CARGO_BIN_EXE_hivemind"),
    r#"' "$@""#
);
const LONGEST_RUN: Duration = Duration::from_secs(120);

pub struct Started {
    began: Instant,
    child: Child,
    errors: NamedTempFile,
}

pub struct Ran {
    pub status: Option<i32>,
    pub lasted: Duration,
    pub output: String,
    errors: NamedTempFile,
}

pub fn settings_with(server: &str, agent: &[&str], folder: &Path) -> String {
    format!(
        r#"{{"server":"{server}","folder":{folder:?},"take":true,"load":1000,"signs":false,"agent":{agent:?}}}"#
    )
}

pub fn computer_with(settings: &str) -> Computer {
    let computer = Computer::with_settings(settings);
    assert!(computer.set_key(KEY.as_bytes()).status.success());
    computer
}

pub fn computer_at(address: &str, agent: &TestAgent) -> Computer {
    computer_with(&settings_with(
        address,
        &[agent.program().to_str().unwrap()],
        agent.folder(),
    ))
    .whose_list_is(&agent.program_of_the_list())
}

pub fn computer_of(server: &TestServer, agent: &TestAgent) -> Computer {
    computer_at(&server.address(), agent)
}

pub fn computer_whose_agent_is(words: &[&str], server: &TestServer, folder: &Path) -> Computer {
    computer_with(&settings_with(&server.address(), words, folder))
}

pub fn in_the_environment_of_a_test(computer: &Computer, mut command: Command) -> Command {
    command
        .env_clear()
        .env("HOME", computer.home())
        .env("PATH", PATH);
    command
}

pub fn copy_of_hivemind_in(folder: &Path) -> PathBuf {
    let hivemind = folder.join("hivemind");
    copy_a_program(Path::new(PROGRAM), &hivemind);
    hivemind
}

pub fn run_of(hivemind: &Path, computer: &Computer) -> Command {
    let mut command = Command::new(hivemind);
    command.args(["work", "take"]);
    in_the_environment_of_a_test(computer, command)
}

pub fn run_on(computer: &Computer) -> Command {
    run_of(Path::new(PROGRAM), computer)
}

pub fn run_through_a_shell(computer: &Computer, script: &str) -> Command {
    let mut command = Command::new(SHELL_THAT_OPENS_FILES_BEYOND_9);
    command.args(["-c", script, PROGRAM, "work", "take"]);
    in_the_environment_of_a_test(computer, command)
}

pub fn work_command_on(computer: &Computer, words: &[&str]) -> Command {
    let mut command = Command::new(PROGRAM);
    command.arg("work").args(words);
    in_the_environment_of_a_test(computer, command)
}

pub fn watcher_on(computer: &Computer, word: &str) -> Command {
    let mut command = Command::new(PROGRAM);
    command.args(["session", "watch", word]);
    in_the_environment_of_a_test(computer, command)
}

pub fn sessions_listed_on(computer: &Computer) -> Ran {
    let mut command = Command::new(PROGRAM);
    command.args(["session", "list"]);
    ran_with(&mut in_the_environment_of_a_test(computer, command))
}

pub fn line_of_a_session(parts: [&str; 4]) -> String {
    format!("{}\n", parts.join("\t"))
}

pub fn shell_on(computer: &Computer, script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script]);
    in_the_environment_of_a_test(computer, command)
}

fn start_reading(input: Stdio, command: &mut Command) -> Started {
    let errors = NamedTempFile::new().unwrap();
    Started {
        began: Instant::now(),
        child: command
            .stdin(input)
            .stdout(Stdio::piped())
            .stderr(errors.reopen().unwrap())
            .spawn()
            .unwrap(),
        errors,
    }
}

pub fn start(command: &mut Command) -> Started {
    start_reading(Stdio::null(), command)
}

pub fn start_with(input: &str, command: &mut Command) -> Started {
    let mut started = start_reading(Stdio::piped(), command);
    let mut pipe = started.child.stdin.take().unwrap();
    pipe.write_all(input.as_bytes()).unwrap();
    started
}

pub fn ran_with(command: &mut Command) -> Ran {
    start(command).ended()
}

pub fn ran_on(computer: &Computer) -> Ran {
    ran_with(&mut run_on(computer))
}

impl Started {
    pub fn process(&self) -> u32 {
        self.child.id()
    }

    pub fn still_runs(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }

    pub fn killed(mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }

    pub fn ended_by(self, signal: Signal) -> Ran {
        let number = self.process().try_into().unwrap();
        signal::kill(Pid::from_raw(number), signal).unwrap();
        self.ended()
    }

    pub fn ended_by_the_signal_15(self) -> Ran {
        self.ended_by(Signal::SIGTERM)
    }

    pub fn ended(mut self) -> Ran {
        while self.still_runs() {
            if self.began.elapsed() > LONGEST_RUN {
                self.killed();
                panic!("the program did not end");
            }
            thread::sleep(Duration::from_millis(5));
        }
        let output = self.child.wait_with_output().unwrap();
        Ran {
            status: output.status.code(),
            lasted: self.began.elapsed(),
            output: String::from_utf8(output.stdout).unwrap(),
            errors: self.errors,
        }
    }
}

impl Ran {
    pub fn errors(&self) -> String {
        fs::read_to_string(self.errors.path()).unwrap()
    }
}
