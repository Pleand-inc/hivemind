#![cfg(test)]

use std::env;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hivemind::companion;
use hivemind::moment::Moment;
use hivemind::own_folder::OwnFolder;
use hivemind::process::Process;
use hivemind::round::Rounds;
use hivemind::watch::Clock;

use crate::agent::TestAgent;
use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::{ATTENDED, PROCESS, hook_command_of};
use crate::processes::{LONGEST_WAIT, kill, wait_until};
use crate::quick_watcher::{quick_clock, seconds};
use crate::runs::{Started, computer_of, in_the_environment_of_a_test, shell_on, start};
use crate::server::{ASKED_FOR_A_WORK, Arrival, Replies, TestServer};
use crate::session::Session;
use crate::session_on_the_record::{S, VARIABLE_OF_THE_SESSION};

const NUMBER: &str = "NUMBER_OF_THE_SESSION";
const BEGAN: &str = "BEGINNING_OF_THE_SESSION";
pub const PROGRAM_OF_THE_COMPANION: &str = "PROGRAM_OF_THE_COMPANION";
const WAIT_FOR_THE_END_OF_THE_INPUT: &str = "read -r line";
const LONGEST_TIME_TO_THE_LOOK_AFTER_A_PAUSE: u64 = 13;
pub const ROOM_OF_A_BUSY_COMPUTER: Duration = Duration::from_secs(2);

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

fn file_of_the_moved_time(home: &Path) -> PathBuf {
    home.join("seconds-by-which-the-time-of-the-day-moved")
}

fn moved_by(file: &Path, moment: Moment) -> Moment {
    let seconds: i64 =
        fs::read_to_string(file).map_or(0, |seconds| seconds.trim().parse().unwrap());
    let by = Duration::from_secs(seconds.unsigned_abs());
    Moment {
        by_the_day: if seconds < 0 {
            moment.by_the_day - by
        } else {
            moment.by_the_day + by
        },
        ..moment
    }
}

impl Computer {
    pub fn moves_the_time_of_the_day_by(&self, seconds: i64) {
        let file = file_of_the_moved_time(self.home());
        let whole = file.with_extension("new");
        fs::write(&whole, seconds.to_string()).unwrap();
        fs::rename(whole, file).unwrap();
    }

    pub fn wants_a_companion_of(&self, session: &Process) {
        let lock = self.lock_of_the_companion_of(session);
        self.own()
            .folder("companions")
            .make_the_file_of_a_lock(lock.file_name().unwrap().to_str().unwrap())
            .unwrap();
    }
}

pub fn within_a_pause_of(pause: u64) -> Range<Duration> {
    seconds(pause)
        ..seconds(pause + LONGEST_TIME_TO_THE_LOOK_AFTER_A_PAUSE) + ROOM_OF_A_BUSY_COMPUTER
}

#[test]
#[ignore = "a test starts it as a companion"]
fn a_companion_whose_clock_is_five_times_as_quick() {
    let quick = quick_clock();
    let moved = file_of_the_moved_time(Path::new(&env::var_os("HOME").unwrap()));
    let clock = Clock {
        now: || moved_by(&moved, (quick.now)()),
        pause: quick.pause,
    };
    let own = own_folder_in_the_environment();
    let rounds = Rounds {
        session: companion::begin_while_the_hook_wants_it(&own, process_in_the_environment())
            .unwrap()
            .unwrap(),
        own,
        hivemind: env::var_os(PROGRAM_OF_THE_COMPANION).unwrap().into(),
        load: || None,
    };
    companion::accompany(&rounds, &clock).unwrap();
}

pub fn quick_companion_on(computer: &Computer, session: &Process) -> Command {
    computer.wants_a_companion_of(session);
    let mut command = Command::new(env::current_exe().unwrap());
    command.args([
        "--ignored",
        "--exact",
        "companions::a_companion_whose_clock_is_five_times_as_quick",
    ]);
    let mut command = in_the_environment_of_a_test(computer, command);
    command
        .env(NUMBER, session.number.to_string())
        .env(BEGAN, session.began.to_string())
        .env(PROGRAM_OF_THE_COMPANION, PROGRAM);
    command
}

pub fn variables_of_a_hook(session: &Process) -> [(&str, String); 3] {
    [
        (PROCESS, session.number.to_string()),
        (ATTENDED, "1".to_owned()),
        (VARIABLE_OF_THE_SESSION, S.to_owned()),
    ]
}

pub fn hook_of(hivemind: &Path, computer: &Computer, session: &Process) -> Command {
    let mut command = hook_command_of(hivemind, computer, "run");
    command.envs(variables_of_a_hook(session));
    command
}

pub fn hook_on(computer: &Computer, session: &Process) -> Command {
    hook_of(Path::new(PROGRAM), computer, session)
}

pub fn hook_with_a_closed_input_on(computer: &Computer, session: &Process) -> Command {
    let mut command = shell_on(computer, r#"exec "$0" hook run <&-"#);
    command.arg(PROGRAM).envs(variables_of_a_hook(session));
    command
}

pub fn companion_with_the_number(computer: &Computer, number: &str) -> Command {
    let mut command = Command::new(PROGRAM);
    command.args(["session", "accompany", number]);
    in_the_environment_of_a_test(computer, command)
}

pub fn companion_on(computer: &Computer, session: &Process) -> Command {
    computer.wants_a_companion_of(session);
    companion_with_the_number(computer, &session.number.to_string())
}

impl OpenSession {
    pub fn new() -> Self {
        Self::with_the_arguments(&[])
    }

    pub fn with_the_arguments(arguments: &[&str]) -> Self {
        let mut child = Command::new("/bin/sh")
            .args(["-c", WAIT_FOR_THE_END_OF_THE_INPUT, "session"])
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let open = Self {
            input: child.stdin.take(),
            process: Process::with_the_number(child.id()).unwrap(),
            child,
        };
        wait_until("the shell of the session in the new process", || {
            let arguments = open.process.arguments();
            arguments.is_some_and(|held| held.contains(&WAIT_FOR_THE_END_OF_THE_INPUT.into()))
        });
        open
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
        let mut command = companion_on(computer, &session.process);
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
    pub fn of_a_server_that_goes_on_after(replies: impl Into<Replies>, agent: TestAgent) -> Self {
        let server = TestServer::that_goes_on_after(replies);
        let computer = computer_of(&server, &agent);
        Self {
            server,
            agent,
            computer,
        }
    }

    pub fn that_waits_for_a_work() -> Self {
        Self::of_a_server_that_goes_on_after(Replies::default(), TestAgent::that_starts_a_session())
    }

    pub fn next_question(&self) -> Arrival {
        self.server
            .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT)
            .pop()
            .unwrap()
    }
}
