#![cfg(test)]

use std::process::Stdio;
use std::time::{Duration, Instant};

use crate::agent::TestAgent;
use crate::companions::{OpenSession, hook_on};
use crate::computer::Computer;
use crate::hook_of_claude_code::{assert_done, one_companion_of};
use crate::processes::is_running;
use crate::runs::{computer_of, ran_with};
use crate::server::{Reply, TestServer};
use crate::session::Session;

const LONGEST_HOOK: Duration = Duration::from_secs(3);

#[test]
fn a_server_that_does_not_answer() {
    let server = TestServer::with(vec![Reply::silence()]);
    let computer = computer_of(&server, &TestAgent::that_starts_a_session());
    let open = OpenSession::new();
    let mut hook = hook_on(&computer, &open.process);
    let start = Instant::now();

    let until_both_pipes_end = hook.stdin(Stdio::null()).output().unwrap();

    let lasted = start.elapsed();
    assert!(lasted < LONGEST_HOOK, "{lasted:?}");
    assert_eq!(until_both_pipes_end.status.code(), Some(0));
    assert_eq!(until_both_pipes_end.stdout, b"");
    assert!(is_running(&one_companion_of(&open, &computer)));
}

#[test]
fn a_work_that_waits_already() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::with_w()],
        TestAgent::that_starts_a_session_after("echo $$ | tell process\nsleep 8"),
    );
    let open = OpenSession::new();

    let hook = ran_with(&mut hook_on(&session.computer, &open.process));

    assert_done(&hook);
    assert!(is_running(&session.agent.process("process")));
}

#[test]
fn the_computer_is_not_ready() {
    let session = Session::that_waits_for_a_work();
    session
        .computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    for computer in [&Computer::new(), &session.computer] {
        let open = OpenSession::new();

        let hook = ran_with(&mut hook_on(computer, &open.process));

        assert_done(&hook);
        assert_eq!(hook.output, "");
    }
}
