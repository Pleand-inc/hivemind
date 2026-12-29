#![cfg(test)]

use std::fs;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::processes::{is_running, kill};
use crate::runs::{computer_of, ran_with, run_on, start, work_command_on};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, told_a_failed_start_of, told_a_pull_request_of,
};
use crate::session::{P, Session, assert_taken, each_command_with_its_step};
use crate::work::W;

#[test]
fn the_run_was_killed_while_the_agent_started() {
    for (command, step) in each_command_with_its_step() {
        let server = TestServer::with(vec![Reply::with_w(), Reply::taken(), Reply::taken()]);
        let agent = TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT);
        let computer = computer_of(&server, &agent);
        let run = start(&mut run_on(&computer));
        let session = agent.process("process");
        run.killed();

        let ran = ran_with(&mut work_command_on(&computer, &command));

        assert!(is_running(&session));
        kill(&session);
        assert_taken(&ran);
        assert_eq!(
            server.seen().said(),
            [
                ASKED_FOR_A_WORK,
                &told_a_failed_start_of(W, "outcome-unknown"),
                &step
            ]
        );
    }
}

#[test]
fn a_record_of_the_version_before() {
    let session = Session::with(vec![Reply::without_a_work(), Reply::taken()]);
    fs::write(
        session.computer.record_file(W),
        r#"{"id":"0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11","asks":"Move the button to the left","state":"started","told":true}"#,
    )
    .unwrap();

    assert_eq!(session.takes_work().status, Some(0));
    assert_taken(&session.links(P));

    let shown = String::from_utf8(session.computer.shown(W).stdout).unwrap();
    assert!(
        shown.ends_with("\n> Move the button to the left\n"),
        "{shown}"
    );
    assert_eq!(
        session.said(),
        [ASKED_FOR_A_WORK, &told_a_pull_request_of(W, P)]
    );
}
