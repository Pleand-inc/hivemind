#![cfg(test)]

use std::time::Duration;

use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::processes::processes_with_the_file;
use crate::runs::{computer_of, copy_of_hivemind_in, ran_with, run_of, run_on, start};
use crate::server::{Reply, TestServer, told_a_session_of};
use crate::work::{ANOTHER_WORK, W};

#[test]
fn a_session_was_started_and_then_a_second_one() {
    let around = TempDir::new().unwrap();
    let hivemind = copy_of_hivemind_in(around.path());
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::with_another_work(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);

    for _ in 0..2 {
        let ran = ran_with(&mut run_of(&hivemind, &computer));
        assert_eq!(ran.status, Some(0), "{}", ran.errors());
    }

    assert_eq!(agent.works_started(), [W, ANOTHER_WORK]);
    let mut watchers = [computer.watcher_of(W), computer.watcher_of(ANOTHER_WORK)];
    let mut all = processes_with_the_file(&hivemind);
    watchers.sort_unstable();
    all.sort_unstable();
    assert_eq!(all, watchers);
}

#[test]
fn the_server_is_slow_to_take_the_start() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken_after(Duration::from_secs(5)),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let mut run = start(&mut run_on(&computer));
    while server.next_arrival() != told_a_session_of(W) {}

    let watcher = computer.watcher_of(W);
    let process = computer.record_of(W).session.unwrap().process;

    assert!(run.still_runs());
    assert_ne!(watcher, run.process().to_string());
    assert_eq!(process.number.to_string(), agent.process_of_the_session());
    assert_eq!(run.ended().status, Some(0));
}

#[test]
fn a_start_that_failed() {
    let around = TempDir::new().unwrap();
    let hivemind = copy_of_hivemind_in(around.path());
    let server = TestServer::that_gives_w();
    let computer = computer_of(&server, &TestAgent::that_runs("exit 1"));

    ran_with(&mut run_of(&hivemind, &computer));

    assert_eq!(processes_with_the_file(&hivemind), [""; 0]);
}
