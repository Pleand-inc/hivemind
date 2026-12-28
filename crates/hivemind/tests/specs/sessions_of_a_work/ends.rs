#![cfg(test)]

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use tempfile::TempDir;

use super::run::{
    computer_whose_agent_is, computer_with, ended, errors_file, ran, run_on, started,
};
use crate::agent::TestAgent;
use crate::computer::give;
use crate::processes::{is_running, kill, wait_until};

#[test]
fn what_the_agent_left_behind_writes_later() {
    let agent =
        TestAgent::that_runs("(sleep 5; echo 'still here'; echo yes | tell written) &\nexit 0");
    let computer = computer_with(&agent);

    let ran = ran(&computer);
    assert_eq!(ran.outcome, "session-started");
    assert!(!ran.errors.contains("still here"));

    assert_eq!(agent.told("written"), "yes\n");
    assert!(
        fs::read_to_string(errors_file(&computer))
            .unwrap()
            .contains("still here\n")
    );
}

#[test]
fn the_agent_leaves_a_session_behind() {
    let agent = TestAgent::that_runs(
        "echo 'session 7c1f'\nsleep 60 &\necho $! | tell process\necho 'no login' >&2\nexit 0",
    );
    let computer = computer_with(&agent);

    let start = Instant::now();
    let ran = ran(&computer);
    let gone = start.elapsed();
    let process = agent.process("process");
    let still_runs = is_running(&process);
    kill(&process);

    assert_eq!(ran.outcome, "session-started");
    assert!(ran.status.success());
    assert!(gone < Duration::from_secs(5), "{gone:?}");
    assert!(still_runs);
    assert!(ran.errors.contains("session 7c1f\n"));
    assert!(ran.errors.contains("no login\n"));
    assert!(!ran.output.contains("session 7c1f"));
}

#[test]
fn an_agent_that_works_in_the_foreground() {
    let agent = TestAgent::that_runs(
        "sleep 60 &\necho $! | tell left\necho $$ | tell process\nexec sleep 60",
    );
    let computer = computer_with(&agent);

    let run = started(&computer, &mut run_on(&computer));
    let process = agent.process("process");
    let start = Instant::now();
    wait_until("the end of the agent", || !is_running(&process));
    let gone = start.elapsed();
    let left = agent.process("left");
    let session_may_run = is_running(&left);
    kill(&left);

    assert!(
        (Duration::from_secs(28)..Duration::from_secs(35)).contains(&gone),
        "{gone:?}"
    );
    assert!(
        ended(&computer, run)
            .outcome
            .starts_with("outcome-unknown: ")
    );
    assert!(session_may_run);
}

#[test]
fn an_agent_that_cannot_be_started() {
    let agent = TestAgent::that_runs("echo yes | tell started");
    let may_not_be_run = agent.program();
    give(&may_not_be_run, 0o644);

    for program in [Path::new("/does/not/exist"), &may_not_be_run] {
        let computer = computer_whose_agent_is(&[program.to_str().unwrap()], agent.folder());

        let outcome = ran(&computer).outcome;

        assert!(outcome.starts_with("agent-not-started: "), "{outcome}");
        assert!(outcome.contains(program.to_str().unwrap()), "{outcome}");
    }
    assert!(!agent.has_told("started"));
}

#[test]
fn a_folder_for_sessions_that_is_gone() {
    let agent = TestAgent::that_runs("echo yes | tell started");
    let gone = TempDir::new().unwrap().path().join("projects");
    let computer = computer_whose_agent_is(&[agent.program().to_str().unwrap()], &gone);

    let outcome = ran(&computer).outcome;

    assert!(outcome.starts_with("agent-not-started: "), "{outcome}");
    assert!(outcome.contains(gone.to_str().unwrap()), "{outcome}");
    assert!(!agent.has_told("started"));
}

#[test]
fn an_agent_that_fails() {
    let failed = ran(&computer_with(&TestAgent::that_runs("exit 3"))).outcome;
    assert_eq!(
        failed,
        "agent-failed: The agent failed with exit status: 3."
    );
}

#[test]
fn an_agent_that_another_process_ends() {
    let agent = TestAgent::that_runs("echo $$ | tell process\nexec sleep 20");
    let computer = computer_with(&agent);

    let run = started(&computer, &mut run_on(&computer));
    kill(&agent.process("process"));

    assert!(ended(&computer, run).outcome.starts_with("agent-failed: "));
}
