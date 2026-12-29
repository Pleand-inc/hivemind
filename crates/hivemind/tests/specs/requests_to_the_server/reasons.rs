#![cfg(test)]

use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::computer::give;
use crate::processes::kill;
use crate::runs::{computer_of, computer_whose_agent_is, ran_on, run_on, start};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, Then, answer, told_a_failed_start_of, told_a_session_of,
};
use crate::work::{ANSWER_WITH_W, W, answer_with_w_held_for};

fn assert_that_the_server_was_told(server: TestServer, reason: &str) {
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &told_a_failed_start_of(W, reason)]
    );
}

#[test]
fn hivemind_stops_after_the_session_was_found() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::silence(),
        Reply::taken(),
        Reply::without_a_work(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let run = start(&mut run_on(&computer));
    while server.next_arrival() != told_a_session_of(W) {}
    run.killed();

    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(agent.works_started(), [W]);
    assert_eq!(
        server.seen().said(),
        [
            ASKED_FOR_A_WORK,
            &told_a_session_of(W),
            &told_a_session_of(W),
            ASKED_FOR_A_WORK,
        ]
    );
}

#[test]
fn the_program_of_the_agent_cannot_be_started() {
    let agent = TestAgent::that_starts_a_session();
    let may_not_be_run = agent.program();
    give(&may_not_be_run, 0o644);

    for program in [Path::new("/does/not/exist"), &may_not_be_run] {
        let program = program.to_str().unwrap();
        let server = TestServer::that_gives_w();

        let ran = ran_on(&computer_whose_agent_is(
            &[program],
            &server,
            agent.folder(),
        ));

        assert!(ran.errors().contains(program), "{}", ran.errors());
        assert_that_the_server_was_told(server, "agent-not-started");
    }
    assert_eq!(agent.works_started(), [""; 0]);
}

#[test]
fn a_folder_for_sessions_that_went_away_while_the_server_was_asked() {
    let agent = TestAgent::that_starts_a_session();
    let projects = TempDir::new().unwrap();
    let is_gone = agent.folder().join("is-gone");
    let server = TestServer::with(vec![
        Reply {
            at_once: Vec::new(),
            then: Then::OnceThereIs(is_gone.clone(), answer(200, ANSWER_WITH_W)),
        },
        Reply::taken(),
    ]);
    let computer = computer_whose_agent_is(
        &[agent.program().to_str().unwrap()],
        &server,
        projects.path(),
    );

    let run = start(&mut run_on(&computer));
    server.next_arrival();
    fs::remove_dir(projects.path()).unwrap();
    fs::write(is_gone, "").unwrap();
    let ran = run.ended();

    assert!(ran.errors().contains(projects.path().to_str().unwrap()));
    assert_eq!(agent.works_started(), [""; 0]);
    assert_that_the_server_was_told(server, "agent-not-started");
}

#[test]
fn the_program_of_the_agent_ends_with_3() {
    let server = TestServer::that_gives_w();

    let ran = ran_on(&computer_of(&server, &TestAgent::that_runs("exit 3")));

    assert!(ran.errors().contains("exit status: 3"), "{}", ran.errors());
    assert_that_the_server_was_told(server, "agent-failed");
}

#[test]
fn the_program_of_the_agent_is_ended_by_another_process() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT);
    let computer = computer_of(&server, &agent);

    let run = start(&mut run_on(&computer));
    kill(&agent.process("process"));
    run.ended();

    assert_that_the_server_was_told(server, "agent-failed");
}

#[test]
fn the_hold_is_too_short() {
    let server = TestServer::with(vec![
        Reply::of(200, &answer_with_w_held_for(29)),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();

    ran_on(&computer_of(&server, &agent));

    assert_eq!(agent.works_started(), [""; 0]);
    assert_that_the_server_was_told(server, "hold-too-short");
}
