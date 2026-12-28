#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::computer::{Computer, PROGRAM};
use crate::processes::kill;
use crate::runs::{computer_of, ran_on, run_on, start};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, told_a_failed_start_of, told_a_session_of,
};
use crate::work::W;

fn put_a_link_to_nothing_in_the_place_of_the_records_of(computer: &Computer) -> PathBuf {
    let works = computer.folder().join("works");
    symlink(computer.home().join("nothing"), &works).unwrap();
    works
}

#[test]
fn the_agent_looks_for_the_record() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::taken()]);
    let agent = TestAgent::that_runs(&format!("'{PROGRAM}' work show {W} | tell shown"));

    assert_eq!(ran_on(&computer_of(&server, &agent)).status, Some(0));

    assert!(
        agent
            .told("shown")
            .ends_with("\n> Move the button to the left\n")
    );
}

#[test]
fn the_record_cannot_be_written() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::taken()]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let works = put_a_link_to_nothing_in_the_place_of_the_records_of(&computer);

    let ran = ran_on(&computer);

    assert_eq!(ran.status, Some(1));
    assert_eq!(ran.output, "");
    assert!(ran.errors().contains(works.to_str().unwrap()));
    assert_eq!(agent.works_started(), [""; 0]);
    assert_eq!(server.seen().said(), [ASKED_FOR_A_WORK]);
}

#[test]
fn the_next_run_after_a_record_that_was_not_written() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::with_w(), Reply::taken()]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let works = put_a_link_to_nothing_in_the_place_of_the_records_of(&computer);
    assert_eq!(ran_on(&computer).status, Some(1));
    fs::remove_file(works).unwrap();

    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(agent.works_started(), [W]);
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, ASKED_FOR_A_WORK, &told_a_session_of(W)]
    );
}

#[test]
fn the_run_was_killed_while_the_agent_started() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::without_a_work(),
    ]);
    let agent = TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT);
    let computer = computer_of(&server, &agent);
    let run = start(&mut run_on(&computer));
    let process = agent.process("process");
    run.killed();

    ran_on(&computer);

    kill(&process);
    assert_eq!(agent.works_started(), [W]);
    assert_eq!(
        server.seen().said(),
        [
            ASKED_FOR_A_WORK,
            &told_a_failed_start_of(W, "outcome-unknown"),
            ASKED_FOR_A_WORK,
        ]
    );
}

#[test]
fn the_run_was_killed_before_the_agent_started() {
    let server = TestServer::with(vec![Reply::taken(), Reply::without_a_work()]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    computer.took(W, "Move the button to the left");

    ran_on(&computer);

    assert_eq!(agent.works_started(), [""; 0]);
    assert_eq!(
        server.seen().said(),
        [
            &told_a_failed_start_of(W, "outcome-unknown"),
            ASKED_FOR_A_WORK
        ]
    );
}
