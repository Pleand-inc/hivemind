#![cfg(test)]

use std::time::{Duration, Instant};

use super::open_files::texts_under;
use crate::agent::TestAgent;
use crate::processes::{is_running, kill, wait_until};
use crate::runs::{computer_of, ran_on, run_on, start};
use crate::server::{ASKED_FOR_A_WORK, TestServer, told_a_failed_start_of, told_a_session_of};
use crate::work::W;

const WRITES_5_SECONDS_AFTER_THE_RUN: &str = "
run=$PPID
(
  while kill -0 $run 2>/dev/null; do sleep 0.1; done
  sleep 5
  echo 'still here' >&2
  echo 'and here'
  echo $? | tell written
) &";
const WRITES_4_MIB: &str = "head -c 4194304 /dev/zero | tr '\\0' a\necho";

#[test]
fn an_agent_that_writes_much() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(WRITES_4_MIB);

    let ran = ran_on(&computer_of(&server, &agent));

    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.errors().len(), 4_194_304 + "\nsession 7c5dcf5d\n".len());
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &told_a_session_of(W)]
    );
}

#[test]
fn what_the_agent_left_behind_writes_later() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(WRITES_5_SECONDS_AFTER_THE_RUN);
    let computer = computer_of(&server, &agent);

    let ran = ran_on(&computer);
    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.errors(), "session 7c5dcf5d\n");

    assert_eq!(agent.told("written"), "0\n");
    assert_eq!(ran.errors(), "session 7c5dcf5d\nstill here\n");
    assert!(
        !texts_under(&computer.folder())
            .concat()
            .contains("and here")
    );
}

#[test]
fn the_agent_leaves_a_session_behind() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after("sleep 60 &\necho $! | tell process");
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
    assert_eq!(ran.errors(), "session 7c5dcf5d\n");
    assert!(!ran.output.contains("session 7c5dcf5d"));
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
