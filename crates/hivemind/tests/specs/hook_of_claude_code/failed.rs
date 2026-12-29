#![cfg(test)]

use std::fs;
use std::process::Command;
use std::time::Duration;

use crate::companions::{OpenSession, hook_of, hook_on};
use crate::computer::Computer;
use crate::hook_of_claude_code::{
    ATTENDED, PROCESS, SaidAtAStart, a_hivemind_whose_companion_is_slow,
    assert_says_that_the_session_takes_no_work, companions_of, said_at_a_start,
};
use crate::processes::processes_with_the_file;
use crate::runs::{copy_of_hivemind_in, ran_with};
use crate::server::Reply;
use crate::session::Session;
use crate::session_on_the_record::assert_holds_each;
use crate::telling_a_person_what_to_mend::{Notice, notice_in};

const WAIT_FOR_A_SLOW_COMPANION: Duration = Duration::from_secs(2);
const LONGEST_HOOK: Duration = Duration::from_secs(3);

fn assert_that_the_hook_names(variable: &str, change: impl FnOnce(&mut Command)) {
    let session = Session::that_waits_for_a_work();
    let hivemind = copy_of_hivemind_in(session.computer.home());
    let open = OpenSession::new();
    let mut hook = hook_of(&hivemind, &session.computer, &open.process);
    change(&mut hook);

    let hook = ran_with(&mut hook);

    let errors = hook.errors();
    assert_eq!(hook.status, Some(1), "{errors}");
    assert_eq!(hook.output, "", "{errors}");
    assert_says_that_the_session_takes_no_work(&errors);
    assert_holds_each(&errors, &["is not told its works", variable]);
    assert_eq!(processes_with_the_file(&hivemind), [""; 0]);
    assert_eq!(session.server.seen().connections, 0);
}

fn assert_that_each_line_names(cause: &str, said: SaidAtAStart) -> Notice {
    let to_the_person = said.to_the_person.unwrap();
    let (on_the_companion, notice) = to_the_person.split_once('\n').unwrap();
    assert_says_that_the_session_takes_no_work(on_the_companion);
    assert_holds_each(on_the_companion, &[cause]);
    assert_holds_each(&said.to_the_session.unwrap(), &["were not read", cause]);
    let notice = notice_in(notice);
    assert_holds_each(&notice.cause, &[cause]);
    notice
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

    let hook = ran_with(hook.env_remove("HOME"));

    assert_that_each_line_names("HOME names no folder", said_at_a_start(&hook));
}

#[test]
fn the_companion_cannot_begin() {
    let computer = Computer::new();
    let open = OpenSession::new();
    fs::write(computer.folder(), "").unwrap();

    let hook = ran_with(&mut hook_on(&computer, &open.process));

    let folder = computer.folder();
    let notice = assert_that_each_line_names(folder.to_str().unwrap(), said_at_a_start(&hook));
    assert_holds_each(&notice.cause, &["Make it a folder that you can read."]);
}

#[test]
fn the_companion_is_slow_to_begin() {
    let session = Session::that_waits_for_a_work();
    session.server.answers_each_list_with(Reply::of(
        200,
        r#"{"yours":[{"name":"oil-the-lift"}],"others":[],"free":[]}"#,
    ));
    let hivemind = a_hivemind_whose_companion_is_slow(&session.agent);
    let open = OpenSession::new();

    let hook = ran_with(&mut hook_of(&hivemind, &session.computer, &open.process));

    let lasted = hook.lasted;
    assert!(
        (WAIT_FOR_A_SLOW_COMPANION..LONGEST_HOOK).contains(&lasted),
        "{lasted:?}"
    );
    let said = said_at_a_start(&hook);
    assert_says_that_the_session_takes_no_work(&said.to_the_person.unwrap());
    assert_holds_each(&said.to_the_session.unwrap(), &["\n  oil-the-lift\n"]);
    assert!(session.agent.has_told("began"));
    assert_eq!(processes_with_the_file(&hivemind), [""; 0]);
    assert_eq!(companions_of(&open, &session.computer), [""; 0]);
}
