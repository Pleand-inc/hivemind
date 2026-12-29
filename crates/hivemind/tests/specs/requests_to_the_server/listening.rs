#![cfg(test)]

use std::process::Stdio;
use std::thread;
use std::time::Duration;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::companions::{Accompanied, OpenSession, hook_of};
use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::a_hivemind_whose_companion_is_slow;
use crate::processes::{is_running, kill, sockets_of, wait_until};
use crate::runs::{computer_of, ran_on, run_on, start, work_command_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, told_a_session_of};
use crate::session::{Session, assert_waits_without_a_socket};
use crate::work::W;

#[test]
fn a_run_that_waits_for_the_server_does_not_listen() {
    let step = told_a_session_of(W);
    for (replies, waits_for) in [
        (vec![Reply::silence()], ASKED_FOR_A_WORK),
        (vec![Reply::with_w(), Reply::silence()], step.as_str()),
    ] {
        let server = TestServer::with(replies);
        let agent = TestAgent::that_starts_a_session();
        let computer = computer_of(&server, &agent);
        let run = start(&mut run_on(&computer));
        while server.next_arrival() != waits_for {}

        let sockets = sockets_of(run.process());

        run.killed();
        assert!(sockets.contains("ESTABLISHED"), "{waits_for}: {sockets}");
        assert!(!sockets.contains("LISTEN"), "{waits_for}: {sockets}");
    }
}

#[test]
fn a_command_that_waits_for_the_server_does_not_listen() {
    let session = Session::with(vec![Reply::silence()]);
    let command = start(&mut work_command_on(&session.computer, &["complete", W]));
    session.server.next_arrival();

    let sockets = sockets_of(command.process());

    command.killed();
    assert!(sockets.contains("ESTABLISHED"), "{sockets}");
    assert!(!sockets.contains("LISTEN"), "{sockets}");
}

#[test]
fn a_command_that_waits_for_a_run_does_not_listen() {
    let session = Session::with(vec![Reply::silence()]);
    let run = session.starts_to_take_work();
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
    let mut command = session.starts(&["complete", W]);

    assert_waits_without_a_socket(&mut command);

    command.killed();
    run.killed();
}

#[test]
fn a_run_that_waits_for_its_agent_does_not_listen() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT);
    let computer = computer_of(&server, &agent);
    let mut run = start(&mut run_on(&computer));
    let process = agent.process("process");

    let sockets = sockets_of(run.process());

    assert!(run.still_runs());
    kill(&process);
    run.ended();
    assert!(!sockets.contains("LISTEN"), "{sockets}");
}

#[test]
fn a_watcher_that_waits_for_its_next_look_does_not_listen() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    ran_on(&computer);

    let watcher = computer.watcher_of(W);

    assert_eq!(sockets_of(&watcher), "");
    assert!(is_running(&watcher));
}

#[test]
fn a_companion_that_waits_for_the_server_does_not_listen() {
    let step = told_a_session_of(W);
    for (replies, waits_for) in [
        (vec![Reply::silence()], ASKED_FOR_A_WORK),
        (vec![Reply::with_w(), Reply::silence()], step.as_str()),
    ] {
        let server = TestServer::with(replies);
        let agent = TestAgent::that_starts_a_session();
        let computer = computer_of(&server, &agent);
        let open = Accompanied::on(&computer);
        while server.next_arrival() != waits_for {}

        let sockets = sockets_of(open.companion());

        assert!(sockets.contains("ESTABLISHED"), "{waits_for}: {sockets}");
        assert!(!sockets.contains("LISTEN"), "{waits_for}: {sockets}");
    }
}

#[test]
fn a_companion_that_waits_for_its_agent_does_not_listen() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT);
    let computer = computer_of(&server, &agent);
    let mut open = Accompanied::on(&computer);
    let process = agent.process("process");

    let sockets = sockets_of(open.companion());

    kill(&process);
    assert!(open.has_its_companion());
    assert!(!sockets.contains("LISTEN"), "{sockets}");
}

#[test]
fn a_companion_that_waits_for_its_next_look_does_not_listen() {
    let session = Session::that_waits_for_a_work();
    let mut open = Accompanied::on(&session.computer);
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);

    wait_until("a companion without a socket", || {
        sockets_of(open.companion()).is_empty()
    });

    assert!(open.has_its_companion());
}

#[test]
fn a_hook_that_waits_for_a_companion_does_not_listen() {
    let session = Session::that_waits_for_a_work();
    let hivemind = a_hivemind_whose_companion_is_slow(&session.agent);
    let open = OpenSession::new();
    let mut hook = start(&mut hook_of(&hivemind, &session.computer, &open.process));
    session.agent.told("began");

    let sockets = sockets_of(hook.process());

    assert!(hook.still_runs());
    hook.ended();
    assert_eq!(sockets, "");
}

#[test]
fn a_program_that_waits_for_a_key_does_not_listen() {
    let computer = Computer::new();
    let mut process = computer
        .at_home(PROGRAM)
        .args(["key", "set"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(500));

    let sockets = sockets_of(process.id());

    assert!(process.try_wait().unwrap().is_none());
    process.kill().unwrap();
    process.wait().unwrap();
    assert_eq!(sockets, "");
}
