#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::companions::{OpenSession, hook_of, hook_on};
use crate::computer::Computer;
use crate::hook_of_claude_code::{
    ATTENDED, PROCESS, a_hivemind_whose_companion_is_slow, companions_of,
};
use crate::processes::processes_with_the_file;
use crate::runs::{Ran, copy_of_hivemind_in, ran_with};
use crate::session::Session;

const WAIT_FOR_A_SLOW_COMPANION: Duration = Duration::from_secs(2);
const LONGEST_HOOK: Duration = Duration::from_secs(3);

fn line_of_a_session_that_takes_no_work(hook: &Ran) -> String {
    let errors = hook.errors();
    assert_eq!(hook.status, Some(1), "{errors}");
    assert_eq!(hook.output, "", "{errors}");
    assert_eq!(errors.lines().count(), 1, "{errors}");
    assert!(errors.contains("This session takes no work"), "{errors}");
    errors
}

fn assert_that_the_hook_names(variable: &str, change: impl FnOnce(&mut Command)) {
    let session = Session::that_waits_for_a_work();
    let hivemind = copy_of_hivemind_in(session.computer.home());
    let open = OpenSession::new();
    let mut hook = hook_of(&hivemind, &session.computer, &open.process);
    change(&mut hook);

    let line = line_of_a_session_that_takes_no_work(&ran_with(&mut hook));

    assert!(line.contains(variable), "{line}");
    assert_eq!(processes_with_the_file(&hivemind), [""; 0]);
}

#[test]
fn a_variable_that_is_missing() {
    let mut ended = OpenSession::new();
    ended.ends();
    let number_of_no_process = ended.number();
    assert_that_the_hook_names(ATTENDED, |hook| {
        hook.env_remove(ATTENDED);
    });
    assert_that_the_hook_names(PROCESS, |hook| {
        hook.env_remove(PROCESS);
    });
    for (variable, value) in [
        (ATTENDED, "yes"),
        (PROCESS, "x"),
        (PROCESS, "two\nlines"),
        (PROCESS, number_of_no_process.as_str()),
    ] {
        assert_that_the_hook_names(variable, |hook| {
            hook.env(variable, value);
        });
    }
}

#[test]
fn no_home() {
    let open = OpenSession::new();
    let mut hook = hook_on(&Computer::new(), &open.process);

    let line = line_of_a_session_that_takes_no_work(&ran_with(hook.env_remove("HOME")));

    assert!(line.contains("HOME"), "{line}");
}

#[test]
fn the_companion_cannot_begin() {
    let computer = Computer::new();
    let open = OpenSession::new();
    fs::write(computer.folder(), "").unwrap();

    let hook = ran_with(&mut hook_on(&computer, &open.process));

    let line = line_of_a_session_that_takes_no_work(&hook);
    let folder: &Path = &computer.folder();
    assert!(line.contains(folder.to_str().unwrap()), "{line}");
}

#[test]
fn the_companion_is_slow_to_begin() {
    let session = Session::that_waits_for_a_work();
    let hivemind = a_hivemind_whose_companion_is_slow(&session.agent);
    let open = OpenSession::new();

    let hook = ran_with(&mut hook_of(&hivemind, &session.computer, &open.process));

    line_of_a_session_that_takes_no_work(&hook);
    let lasted = hook.lasted;
    assert!(
        (WAIT_FOR_A_SLOW_COMPANION..LONGEST_HOOK).contains(&lasted),
        "{lasted:?}"
    );
    assert!(session.agent.has_told("began"));
    assert_eq!(processes_with_the_file(&hivemind), [""; 0]);
    assert_eq!(companions_of(&open, &session.computer), [""; 0]);
}
