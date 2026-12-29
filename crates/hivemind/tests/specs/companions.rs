#![cfg(test)]

use std::env;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hivemind::companion::{self, Companion};
use hivemind::own_folder::OwnFolder;
use hivemind::process::Process;

use crate::agent::TestAgent;
use crate::computer::{Computer, PROGRAM};
use crate::processes::{LONGEST_WAIT, kill};
use crate::quick_watcher::quick_clock;
use crate::runs::{Started, computer_of, in_the_environment_of_a_test, start};
use crate::server::{Reply, TestServer};
use crate::session::Session;

const NUMBER: &str = "NUMBER_OF_THE_SESSION";
const BEGAN: &str = "BEGINNING_OF_THE_SESSION";

pub struct OpenSession {
    child: Child,
    input: Option<ChildStdin>,
    pub process: Process,
}

pub struct Accompanied {
    pub session: OpenSession,
    companion: Started,
}

fn process_in_the_environment() -> Process {
    let number = env::var(NUMBER).unwrap().parse().unwrap();
    Process {
        began: env::var(BEGAN).unwrap().parse().unwrap(),
        ..Process::with_the_number(number).unwrap()
    }
}

fn own_folder_in_the_environment() -> OwnFolder {
    OwnFolder::of(Path::new(&env::var_os("HOME").unwrap()))
}

#[test]
#[ignore = "a test starts it as a companion"]
fn a_companion_whose_clock_is_five_times_as_quick() {
    let companion = Companion {
        own: own_folder_in_the_environment(),
        process: process_in_the_environment(),
        hivemind: PROGRAM.into(),
    };
    companion.accompany(&quick_clock()).unwrap();
}

#[test]
#[ignore = "a test starts it as a hook"]
fn a_hook_that_starts_a_companion() {
    companion::start(
        &own_folder_in_the_environment(),
        &process_in_the_environment(),
        Path::new(PROGRAM),
    )
    .unwrap();
}

fn command_of_a_test(name: &str, computer: &Computer, session: &Process) -> Command {
    let mut command = Command::new(env::current_exe().unwrap());
    command.args(["--ignored", "--exact", &format!("companions::{name}")]);
    let mut command = in_the_environment_of_a_test(computer, command);
    command
        .env(NUMBER, session.number.to_string())
        .env(BEGAN, session.began.to_string());
    command
}

pub fn variables_of_a_hook(session: &Process) -> String {
    format!("{NUMBER}={} {BEGAN}={}", session.number, session.began)
}

pub fn quick_companion_on(computer: &Computer, session: &Process) -> Command {
    command_of_a_test(
        "a_companion_whose_clock_is_five_times_as_quick",
        computer,
        session,
    )
}

pub fn hook_on(computer: &Computer, session: &Process) -> Command {
    command_of_a_test("a_hook_that_starts_a_companion", computer, session)
}

pub fn companion_on(computer: &Computer, number: &str) -> Command {
    let mut command = Command::new(PROGRAM);
    command.args(["session", "accompany", number]);
    in_the_environment_of_a_test(computer, command)
}

impl OpenSession {
    pub fn new() -> Self {
        let mut child = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        Self {
            input: child.stdin.take(),
            process: Process::with_the_number(child.id()).unwrap(),
            child,
        }
    }

    pub fn number(&self) -> String {
        self.process.number.to_string()
    }

    pub fn ends_and_is_not_collected(&mut self) {
        self.input = None;
    }

    pub fn ends(&mut self) {
        self.ends_and_is_not_collected();
        self.child.wait().unwrap();
    }

    pub fn is_killed(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }

    pub fn accompanied_by(self, command: &mut Command) -> Accompanied {
        Accompanied {
            session: self,
            companion: start(command),
        }
    }
}

impl Drop for OpenSession {
    fn drop(&mut self) {
        self.is_killed();
    }
}

impl Accompanied {
    pub fn quickly_on(computer: &Computer) -> Self {
        let session = OpenSession::new();
        let mut command = quick_companion_on(computer, &session.process);
        session.accompanied_by(&mut command)
    }

    pub fn on(computer: &Computer) -> Self {
        let session = OpenSession::new();
        let mut command = companion_on(computer, &session.number());
        session.accompanied_by(&mut command)
    }

    pub fn companion(&self) -> u32 {
        self.companion.process()
    }

    pub fn has_its_companion(&mut self) -> bool {
        self.companion.still_runs()
    }

    pub fn wait_for_the_end_of_the_companion(&mut self, longest: Duration) {
        let start = Instant::now();
        while self.has_its_companion() {
            assert!(start.elapsed() < longest, "the companion did not end");
            thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn loses_its_companion(&mut self) {
        if self.has_its_companion() {
            kill(&self.companion().to_string());
            self.wait_for_the_end_of_the_companion(LONGEST_WAIT);
        }
    }
}

impl Drop for Accompanied {
    fn drop(&mut self) {
        self.loses_its_companion();
    }
}

impl Session {
    pub fn of_a_server_that_goes_on_after(replies: Vec<Reply>, agent: TestAgent) -> Self {
        let server = TestServer::that_goes_on_after(replies);
        let computer = computer_of(&server, &agent);
        Self {
            server,
            agent,
            computer,
        }
    }

    pub fn that_waits_for_a_work() -> Self {
        Self::of_a_server_that_goes_on_after(Vec::new(), TestAgent::that_starts_a_session())
    }
}
