#![cfg(test)]

use std::fs;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::processes::{is_running, kill};
use crate::runs::{computer_of, ran_on, run_on, start};
use crate::server::{Reply, TestServer};
use crate::work::{ANOTHER_WORK, W};

#[test]
fn two_runs_at_once() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::taken()]);
    let agent = TestAgent::that_runs("echo yes | tell started\nsleep 5");
    let computer = computer_of(&server, &agent);
    let mut first = start(&mut run_on(&computer));
    agent.told("started");

    let second = ran_on(&computer);

    assert!(first.still_runs());
    assert_eq!(second.status, Some(1));
    assert_eq!(second.output, "");
    assert!(second.errors().contains("Another run"));
    assert_eq!(first.ended().status, Some(0));
    assert_eq!(server.seen().connections, 2);
    assert_eq!(agent.works_started(), [W]);
}

#[test]
fn two_persons_at_once() {
    let server = TestServer::with(vec![Reply::with_w()]);
    let agent = TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT);
    let computer = computer_of(&server, &agent);
    let server_of_the_other = TestServer::with(vec![Reply::with_another_work(), Reply::taken()]);
    let agent_of_the_other = TestAgent::that_starts_a_session();
    let computer_of_the_other = computer_of(&server_of_the_other, &agent_of_the_other);
    let mut first = start(&mut run_on(&computer));
    let process = agent.process("process");

    let second = ran_on(&computer_of_the_other);

    assert!(first.still_runs());
    assert_eq!(second.status, Some(0));
    assert_eq!(agent_of_the_other.works_started(), [ANOTHER_WORK]);
    kill(&process);
    first.ended();
}

#[test]
fn a_run_after_one_that_was_killed() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::without_a_work(),
    ]);
    let agent = TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT);
    let computer = computer_of(&server, &agent);
    let first = start(&mut run_on(&computer));
    let process = agent.process("process");
    first.killed();

    let second = ran_on(&computer);

    assert!(is_running(&process));
    kill(&process);
    assert_eq!(second.status, Some(0));
    assert_eq!(server.seen().requests.len(), 3);
}

#[test]
fn a_run_that_was_stopped_while_it_wrote_a_record() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::taken()]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    computer.took(W, "Move the button to the left");
    let record = computer.record_file(W);
    let whole = fs::read(&record).unwrap();
    let unfinished = record.with_extension("json.new");
    fs::write(&unfinished, &whole[..whole.len() / 2]).unwrap();
    fs::remove_file(&record).unwrap();

    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(agent.works_started(), [W]);
    assert!(!unfinished.exists());
}
