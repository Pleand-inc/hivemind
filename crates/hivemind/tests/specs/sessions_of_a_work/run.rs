#![cfg(test)]

use std::env;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

use hivemind::agent;
use hivemind::key;
use hivemind::own_folder::OwnFolder;
use hivemind::requests::Server;
use hivemind::settings;

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::work::{KEY, w};

pub const HOME_OF_THE_RUN: &str = "HIVEMIND_TEST_HOME";
pub const PATH: &str = "/usr/bin:/bin";
pub const ARGUMENTS_OF_A_RUN: [&str; 3] = [
    "--ignored",
    "--exact",
    "sessions_of_a_work::run::a_start_in_a_process_of_its_own",
];

pub struct Ran {
    pub status: ExitStatus,
    pub output: String,
    pub errors: String,
    pub outcome: String,
}

pub fn program_of_the_tests() -> PathBuf {
    env::current_exe().unwrap()
}

pub fn computer_whose_agent_is(words: &[&str], folder: &Path) -> Computer {
    let computer = Computer::with_settings(&format!(
        r#"{{"server":"http://127.0.0.1:9","folder":{folder:?},"agent":{words:?}}}"#
    ));
    assert!(computer.set_key(KEY.as_bytes()).status.success());
    computer
}

pub fn computer_with(agent: &TestAgent) -> Computer {
    computer_whose_agent_is(&[agent.program().to_str().unwrap()], agent.folder())
}

pub fn at_the_home_of(computer: &Computer, mut command: Command) -> Command {
    command
        .env_clear()
        .env("HOME", computer.home())
        .env("PATH", PATH)
        .env(HOME_OF_THE_RUN, computer.home());
    command
}

pub fn run_on(computer: &Computer) -> Command {
    let mut command = Command::new(program_of_the_tests());
    command.args(ARGUMENTS_OF_A_RUN);
    at_the_home_of(computer, command)
}

pub fn errors_file(computer: &Computer) -> PathBuf {
    computer.home().join("errors")
}

pub fn started(computer: &Computer, command: &mut Command) -> Child {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(File::create(errors_file(computer)).unwrap())
        .spawn()
        .unwrap()
}

pub fn ended(computer: &Computer, run: Child) -> Ran {
    let output = run.wait_with_output().unwrap();
    Ran {
        status: output.status,
        output: String::from_utf8(output.stdout).unwrap(),
        errors: fs::read_to_string(errors_file(computer)).unwrap(),
        outcome: fs::read_to_string(computer.home().join("outcome")).unwrap(),
    }
}

pub fn ran(computer: &Computer) -> Ran {
    ended(computer, started(computer, &mut run_on(computer)))
}

pub fn home_of_the_run() -> PathBuf {
    PathBuf::from(env::var_os(HOME_OF_THE_RUN).unwrap())
}

#[test]
#[ignore = "other tests start it as the run that starts the agent"]
fn a_start_in_a_process_of_its_own() {
    let home = home_of_the_run();
    let own = OwnFolder::of(&home);
    let settings = settings::of_this_computer(&own).unwrap();
    let server = Server::at(settings.server, key::of_this_computer(&own).unwrap());

    let outcome = match agent::start(&settings.agent, &settings.folder, &w()) {
        Ok(()) => "session-started".to_owned(),
        Err(failure) => format!("{}: {failure}", failure.reason().word()),
    };

    drop(server);
    fs::write(home.join("outcome"), outcome).unwrap();
}
