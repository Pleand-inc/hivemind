#![cfg(test)]

use std::time::{Duration, Instant};

use crate::agent::TestAgent;
use crate::processes::{is_running, kill, wait_until};
use crate::runs::{computer_of, ran_on, run_on, start};
use crate::server::{ASKED_FOR_A_WORK, TestServer, told_a_failed_start_of, told_a_session_of};
use crate::work::W;

const WRITES_5_SECONDS_AFTER_THE_RUN: &str = "
run=$PPID
(while kill -0 $run 2>/dev/null; do sleep 0.1; done; sleep 5; echo 'still here'; echo yes | tell written) &
exit 0";

#[test]
fn what_the_agent_left_behind_writes_later() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(WRITES_5_SECONDS_AFTER_THE_RUN);

    let ran = ran_on(&computer_of(&server, &agent));
    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.errors(), "");

    assert_eq!(agent.told("written"), "yes\n");
    assert_eq!(ran.errors(), "still here\n");
}

#[test]
fn the_agent_leaves_a_session_behind() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(
        "echo 'session 7c1f'\nsleep 60 &\necho $! | tell process\necho 'no login' >&2\nexit 0",
    );
    let computer = computer_of(&server, &agent);

    let start_of_the_run = Instant::now();
    let run = start(&mut run_on(&computer));
    assert_eq!(server.next_arrival(), ASKED_FOR_A_WORK);
    assert_eq!(server.next_arrival(), told_a_session_of(W));
    let gone = start_of_the_run.elapsed();
    let ran = run.ended();
    let process = agent.process("process");
    let still_runs = is_running(&process);
    kill(&process);

    assert!(gone < Duration::from_secs(5), "{gone:?}");
    assert!(still_runs);
    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.errors(), "session 7c1f\nno login\n");
    assert!(!ran.output.contains("session 7c1f"));
}

#[test]
fn an_agent_that_works_in_the_foreground() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(
        "sleep 60 &\necho $! | tell left\necho $$ | tell process\nexec sleep 60",
    );
    let computer = computer_of(&server, &agent);

    let run = start(&mut run_on(&computer));
    let process = agent.process("process");
    let start_of_the_agent = Instant::now();
    wait_until("the end of the agent", || !is_running(&process));
    let gone = start_of_the_agent.elapsed();
    let left = agent.process("left");
    let session_may_run = is_running(&left);
    kill(&left);
    run.ended();

    assert!(
        (Duration::from_secs(28)..Duration::from_secs(35)).contains(&gone),
        "{gone:?}"
    );
    assert!(session_may_run);
    assert_eq!(
        server.seen().said(),
        [
            ASKED_FOR_A_WORK,
            &told_a_failed_start_of(W, "outcome-unknown")
        ]
    );
}
