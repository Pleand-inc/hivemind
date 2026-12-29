#![cfg(test)]

use std::fs;
use std::io;
use std::net::TcpListener;
use std::path::Path;

use nix::pty::openpty;
use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::computer::{PROGRAM, text_of};
use crate::processes::is_running;
use crate::runs::{
    computer_at, computer_of, copy_of_hivemind_in, ran_on, ran_with, run_of, run_on,
    run_through_a_shell,
};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, told_a_session_of};
use crate::work::{KEY, W};

const TOLD_LATER: &str = "hivemind tells it later";
const NOT_OF_THIS_COMPUTER: &str =
    "does not count 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11 as a work of this computer";

fn line_of_w() -> String {
    format!("{W}\n")
}

fn with_two_works() -> TestServer {
    TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::with_another_work(),
        Reply::taken(),
    ])
}

fn assert_that_one_work_was_taken(server: TestServer, agent: &TestAgent) {
    assert_eq!(agent.works_started(), [W]);
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK.to_owned(), told_a_session_of(W)]
    );
}

#[test]
fn the_server_has_two_works_and_no_terminal_is_there() {
    let server = with_two_works();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);

    let ran = ran_with(&mut run_through_a_shell(&computer, r#"exec "$0" "$@" <&-"#));

    assert_eq!(ran.status, Some(0));
    assert_that_one_work_was_taken(server, &agent);
}

#[test]
fn the_server_has_two_works_and_nobody_types_at_the_terminal() {
    let server = with_two_works();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let terminal = openpty(None, None).unwrap();

    let mut run = run_on(&computer)
        .stdin(terminal.slave.try_clone().unwrap())
        .stdout(terminal.slave.try_clone().unwrap())
        .stderr(terminal.slave.try_clone().unwrap())
        .spawn()
        .unwrap();

    assert_eq!(run.wait().unwrap().code(), Some(0));
    assert_that_one_work_was_taken(server, &agent);
}

#[test]
fn a_session_was_started() {
    let server = TestServer::that_gives_w();

    let ran = ran_on(&computer_of(&server, &TestAgent::that_starts_a_session()));

    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.output, line_of_w());
}

#[test]
fn the_watcher_was_not_started() {
    let around = TempDir::new().unwrap();
    let hivemind = copy_of_hivemind_in(around.path());
    let without_the_program =
        TestAgent::that_starts_a_session_after(&format!("rm '{}'", hivemind.display()));
    let with_the_program = TestAgent::that_starts_a_session();

    for (agent, hivemind, has_the_folder) in [
        (without_the_program, hivemind.as_path(), true),
        (with_the_program, Path::new(PROGRAM), false),
    ] {
        let server = TestServer::that_gives_w();
        let computer = computer_of(&server, &agent);
        if !has_the_folder {
            fs::write(computer.folder_of_the_watchers(), "").unwrap();
        }

        let ran = ran_with(&mut run_of(hivemind, &computer));

        assert_eq!(ran.status, Some(1));
        assert_eq!(ran.output, line_of_w());
        let told = format!("Nothing watches the session of the work {W}.");
        assert!(ran.errors().contains(&told), "{}", ran.errors());
        assert!(!ran.errors().contains(KEY));
        assert!(is_running(&agent.process_of_the_session()));
        assert_that_one_work_was_taken(server, &agent);
    }
}

#[test]
fn a_watcher_that_was_not_started_is_told_beside_a_step_that_was_not_taken() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::of(500, "")]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    fs::write(computer.folder_of_the_watchers(), "").unwrap();

    let ran = ran_on(&computer);

    assert_eq!(ran.status, Some(1));
    for told in ["Nothing watches the session", TOLD_LATER] {
        assert_eq!(ran.errors().matches(told).count(), 1, "{told}");
    }
}

#[test]
fn no_work() {
    let server = TestServer::with(vec![Reply::without_a_work()]);

    let ran = ran_on(&computer_of(&server, &TestAgent::that_starts_a_session()));

    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.output, "");
    assert_eq!(ran.errors(), "The server has no work for this computer.\n");
    assert!(!ran.errors().contains(KEY));
}

#[test]
fn the_start_failed() {
    let server = TestServer::that_gives_w();

    let ran = ran_on(&computer_of(&server, &TestAgent::that_runs("exit 1")));

    assert_eq!(ran.status, Some(1));
    assert_eq!(ran.output, "");
    assert!(ran.errors().contains(W));
    assert!(ran.errors().contains("agent-failed"));
    assert!(!ran.errors().contains(KEY));
}

#[test]
fn the_server_did_not_take_the_step() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::of(500, "")]);

    let ran = ran_on(&computer_of(&server, &TestAgent::that_starts_a_session()));

    assert_eq!(ran.status, Some(1));
    assert_eq!(ran.output, line_of_w());
    assert!(ran.errors().contains(TOLD_LATER));
    assert!(!ran.errors().contains(KEY));
}

#[test]
fn a_failed_start_whose_step_was_not_taken_is_told_with_both() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::of(500, "")]);

    let ran = ran_on(&computer_of(&server, &TestAgent::that_runs("exit 1")));

    assert_eq!(ran.status, Some(1));
    assert_eq!(ran.output, "");
    assert!(ran.errors().contains(TOLD_LATER));
    assert!(ran.errors().contains("agent-failed"));
}

#[test]
fn the_server_gave_the_work_to_another_computer() {
    for status in [409, 404] {
        let server = TestServer::with(vec![Reply::with_w(), Reply::of(status, "")]);

        let ran = ran_on(&computer_of(&server, &TestAgent::that_starts_a_session()));

        assert_eq!(ran.status, Some(1), "{status}");
        assert_eq!(ran.output, line_of_w(), "{status}");
        assert!(ran.errors().contains(NOT_OF_THIS_COMPUTER), "{status}");
        assert!(!ran.errors().contains(TOLD_LATER), "{status}");
        assert!(!ran.errors().contains(KEY), "{status}");
    }
}

#[test]
fn the_server_gave_no_work_that_can_be_read() {
    let agent = TestAgent::that_starts_a_session();
    let address_of_nobody = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", listener.local_addr().unwrap())
    };
    let mut told = vec![ran_on(&computer_at(&address_of_nobody, &agent))];
    for reply in [
        Reply::of(401, ""),
        Reply::of(500, ""),
        Reply::of(200, "no JSON"),
    ] {
        let server = TestServer::with(vec![reply]);
        told.push(ran_on(&computer_of(&server, &agent)));
    }

    for (ran, what) in told
        .iter()
        .zip(["no answer", "status 401", "status 500", "no JSON"])
    {
        assert_eq!(ran.status, Some(1), "{what}");
        assert_eq!(ran.output, "", "{what}");
        assert!(ran.errors().contains(what), "{what}: {}", ran.errors());
        assert!(!ran.errors().contains(KEY), "{what}");
    }
    assert_eq!(agent.works_started(), [""; 0]);
}

#[test]
fn a_run_whose_output_nobody_reads_ends_with_1_and_the_server_has_the_step() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);

    let (reader, writer) = io::pipe().unwrap();
    drop(reader);

    let output = run_on(&computer).stdout(writer).output().unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(text_of(&output).contains("\nThe output could not be written"));
    assert_that_one_work_was_taken(server, &agent);
}

#[test]
fn a_run_whose_standard_error_nobody_reads_starts_its_session() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let (reader, writer) = io::pipe().unwrap();
    drop(reader);

    let output = run_on(&computer_of(&server, &agent))
        .stderr(writer)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_that_one_work_was_taken(server, &agent);
}

#[test]
fn an_argument_is_not_taken() {
    let server = TestServer::with(Vec::new());
    let computer = computer_of(&server, &TestAgent::that_starts_a_session());

    let ran = ran_with(run_on(&computer).arg(W));

    assert_eq!(ran.status, Some(2));
    assert_eq!(server.seen().connections, 0);
}
