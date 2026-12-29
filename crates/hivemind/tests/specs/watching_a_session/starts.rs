#![cfg(test)]

use std::env;
use std::fs::File;
use std::thread;
use std::time::Duration;

use hivemind::detached::{Detached, Failure};
use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::processes::processes_with_the_file;
use crate::runs::{
    computer_of, copy_of_hivemind_in, line_of_a_session, ran_with, run_of, run_on,
    sessions_listed_on, start,
};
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
    let listed = sessions_listed_on(&computer);

    assert!(run.still_runs());
    assert_ne!(watcher, run.process().to_string());
    let process = agent.process_of_the_session();
    assert_eq!(
        listed.output,
        line_of_a_session([W, &process, "working", "watched"])
    );
    assert_eq!(run.ended().status, Some(0));
}

#[test]
#[ignore = "a test starts it as a watcher"]
fn a_watcher_that_takes_no_lock_and_opens_the_file_that_its_last_word_names() {
    let _open_until_it_ends = File::create(env::args().next_back().unwrap()).unwrap();
    thread::sleep(Duration::from_secs(60));
}

fn start_of_a_watcher_on(computer: &Computer, words: &[&str]) -> Result<(), Failure> {
    Detached::known_by_its_lock(computer.own().folder("sessions"), W)
        .start(&env::current_exe().unwrap(), words)
}

#[test]
fn a_watcher_that_takes_no_lock_is_ended_and_not_counted_as_started() {
    let computer = Computer::new();
    let file = computer.home().join("opened");

    let started = start_of_a_watcher_on(
        &computer,
        &[
            "--ignored",
            "watching_a_session::starts::a_watcher_that_takes_no_lock_and_opens",
            "--skip",
            file.to_str().unwrap(),
        ],
    );

    assert!(matches!(started, Err(Failure::DidNotTakeTheLock)));
    assert!(file.exists());
    assert_eq!(processes_with_the_file(&file), [""; 0]);
}

#[test]
fn a_watcher_that_ends_before_it_takes_its_lock_is_not_counted_as_started() {
    let started = start_of_a_watcher_on(&Computer::new(), &["--exact", "the name of no test"]);

    assert!(matches!(started, Err(Failure::Ended(_))));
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
