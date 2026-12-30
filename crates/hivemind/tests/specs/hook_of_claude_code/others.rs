#![cfg(test)]

use crate::companions::{OpenSession, hook_of};
use crate::hook_of_claude_code::{ATTENDED, assert_done};
use crate::processes::processes_with_the_file;
use crate::runs::{Ran, copy_of_hivemind_in, ran_with};
use crate::session::Session;
use crate::session_on_the_record::{SESSION_OF_W, VARIABLE_OF_THE_SESSION};
use crate::work::W;

const THROUGH_A_BRIDGE: [&str; 2] = ["--sdk-url", "https://bridge.example/s/1"];

fn ran_without_a_companion(arguments: &[&str], variables: &[(&str, &str)]) -> Ran {
    let session = Session::that_waits_for_a_work();
    session
        .computer
        .holds_the_id_of_a_session_of(W, SESSION_OF_W);
    let hivemind = copy_of_hivemind_in(session.computer.home());
    let open = OpenSession::with_the_arguments(arguments);
    let mut hook = hook_of(&hivemind, &session.computer, &open.process);

    let ran = ran_with(hook.envs(variables.iter().copied()));

    assert_done(&ran);
    assert_eq!(processes_with_the_file(&hivemind), [""; 0]);
    ran
}

fn assert_that_the_hook_starts_nothing(arguments: &[&str], variables: &[(&str, &str)]) {
    assert_eq!(ran_without_a_companion(arguments, variables).output, "");
}

#[test]
fn a_headless_run_and_a_session_in_the_background() {
    for arguments in [&["-p", "Say what --sdk-url does"][..], &[]] {
        assert_that_the_hook_starts_nothing(arguments, &[(ATTENDED, "0")]);
    }
}

#[test]
fn a_cloud_session() {
    let remote = ("CLAUDE_CODE_REMOTE", "true");
    assert_that_the_hook_starts_nothing(&[], &[remote, (ATTENDED, "1")]);
    assert_that_the_hook_starts_nothing(&THROUGH_A_BRIDGE, &[remote, (ATTENDED, "0")]);
}

#[test]
fn the_session_of_a_work() {
    let of_w = (VARIABLE_OF_THE_SESSION, SESSION_OF_W);

    let ran = ran_without_a_companion(&[], &[(ATTENDED, "0"), of_w]);

    assert!(ran.output.contains(W), "{}", ran.output);
}
