#![cfg(test)]

use std::process::Stdio;
use std::time::{Duration, Instant};

use crate::agent::TestAgent;
use crate::companions::{OpenSession, hook_of, hook_on};
use crate::computer::Computer;
use crate::hook_of_claude_code::{
    a_hivemind_whose_companion_is_slow, assert_done, one_companion_of,
};
use crate::processes::is_running;
use crate::runs::{computer_of, ran_with};
use crate::server::{Reply, TestServer, Then, answer};
use crate::session::Session;
use crate::terminal::{HOLDER, NEVER_ENDS, TestTerminal};

const FIRST_REQUESTS_OF_THE_HOOK_AND_THE_COMPANION: usize = 2;

#[test]
fn a_server_that_does_not_answer() {
    let server = TestServer::with(vec![
        Reply::silence();
        FIRST_REQUESTS_OF_THE_HOOK_AND_THE_COMPANION
    ]);
    let computer = computer_of(&server, &TestAgent::that_starts_a_session());
    let open = OpenSession::new();
    let mut hook = hook_on(&computer, &open.process);
    let start = Instant::now();

    let until_both_pipes_end = hook.stdin(Stdio::null()).output().unwrap();

    let lasted = start.elapsed();
    assert!(
        (Duration::from_millis(4_900)..Duration::from_secs(7)).contains(&lasted),
        "{lasted:?}"
    );
    assert_eq!(until_both_pipes_end.status.code(), Some(0));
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
    session.computer.takes_no_work();
    for computer in [&Computer::new(), &session.computer] {
        let open = OpenSession::new();

        let hook = ran_with(&mut hook_on(computer, &open.process));

        assert_done(&hook);
        assert!(!hook.output.contains("takes no work"), "{}", hook.output);
    }
}

#[test]
fn each_of_the_three_waits_is_long() {
    let session = Session::that_waits_for_a_work();
    session.server.answers_each_list_with(Reply {
        at_once: Vec::new(),
        then: Then::After(
            Duration::from_secs(4),
            answer(
                200,
                r#"{"yours":[{"name":"move-the-button"}],"others":[],"free":[]}"#,
            ),
        ),
    });
    let hivemind = a_hivemind_whose_companion_is_slow(&session.agent);
    let open = OpenSession::new();
    let terminal = TestTerminal::whose_program_does(NEVER_ENDS);
    let mut hook = hook_of(&hivemind, &session.computer, &open.process);

    let hook = ran_with(hook.env(HOLDER, terminal.program()));

    assert_done(&hook);
    assert!(hook.output.contains("move-the-button"), "{}", hook.output);
    let the_three_waits = Duration::from_secs(7);
    assert!(
        (the_three_waits..Duration::from_secs(9)).contains(&hook.lasted),
        "{:?}",
        hook.lasted
    );
}

#[test]
fn both_waits_are_long() {
    let session = Session::that_waits_for_a_work();
    session.server.answers_each_list_with(Reply::silence());
    let hivemind = a_hivemind_whose_companion_is_slow(&session.agent);
    let open = OpenSession::new();

    let hook = ran_with(&mut hook_of(&hivemind, &session.computer, &open.process));

    assert_done(&hook);
    let both_waits = Duration::from_millis(6_900);
    assert!(
        (both_waits..Duration::from_secs(9)).contains(&hook.lasted),
        "{:?}",
        hook.lasted
    );
}
