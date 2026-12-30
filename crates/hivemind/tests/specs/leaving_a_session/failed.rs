#![cfg(test)]

use std::fs;
use std::process::Command;

use super::{
    LeftSession, assert_says_that_it_is_not_known, assert_says_that_nothing_was_let_go_of,
    left_with, told_the_leaving_of,
};
use crate::companions::OpenSession;
use crate::computer::{Computer, give};
use crate::hook_of_claude_code::{ATTENDED, PROCESS};
use crate::requests_to_the_server::redirects::redirect;
use crate::server::Reply;
use crate::session_on_the_record::{
    S, VARIABLE_OF_THE_SESSION, address_at_which_nothing_listens, line_of_a_failure,
};
use crate::work::{ANOTHER_WORK, KEY, W};

fn left_while_nothing_listens() -> LeftSession {
    let left = LeftSession::answered_with(Vec::new());
    left.computer
        .replace_in_the_settings(&left.server.address(), &address_at_which_nothing_listens());
    left
}

#[test]
fn the_server_does_not_take_it() {
    let without_a_server = left_while_nothing_listens();
    assert_says_that_it_is_not_known(
        &without_a_server.is_left(),
        "The server gave no answer: io: Connection refused",
    );

    for (reply, happened) in [
        (
            Reply::silence(),
            "The server gave no answer within 5 seconds. ",
        ),
        (
            Reply::of(401, ""),
            "The server answered with the status 401. ",
        ),
        (
            Reply::of(409, ""),
            "The server answered with the status 409. ",
        ),
        (
            Reply::of(500, ""),
            "The server answered with the status 500. ",
        ),
        (
            redirect(307, "https://elsewhere.example"),
            "The server answered with the status 307. ",
        ),
    ] {
        let left = LeftSession::answered_with(vec![reply]);

        assert_says_that_it_is_not_known(&left.is_left(), happened);

        assert_eq!(left.said(), [told_the_leaving_of(S)], "{happened}");
    }
}

fn assert_is_not_sent_after(prepare: impl FnOnce(&Computer, &mut Command), at_fault: &[&str]) {
    let left = LeftSession::answered_with(Vec::new());
    let mut hook = left.hook();
    prepare(&left.computer, &mut hook);

    let hook = left_with(&mut hook);

    assert_says_that_nothing_was_let_go_of(&hook, at_fault);
    assert_eq!(left.said(), [""; 0], "{at_fault:?}");
}

#[test]
fn the_computer_cannot_send_it() {
    let settings = "/.hivemind/settings.json";
    assert_is_not_sent_after(
        |computer, _| computer.replace_in_the_settings(r#""take""#, r#""takes""#),
        &[settings, r#""takes""#],
    );
    assert_is_not_sent_after(
        |computer, _| give(&computer.settings_file(), 0o000),
        &[settings, "Permission denied"],
    );
    assert_is_not_sent_after(
        |computer, _| give(&computer.key_file(), 0o000),
        &["/.hivemind/key", "Permission denied"],
    );
    assert_is_not_sent_after(
        |computer, _| {
            fs::remove_dir_all(computer.folder()).unwrap();
            fs::write(computer.folder(), "").unwrap();
        },
        &["/.hivemind", "Not a directory"],
    );
    assert_is_not_sent_after(
        |computer, _| {
            for work in [W, ANOTHER_WORK] {
                computer.holds_the_id_of_a_session_of(work, S);
            }
        },
        &[W, ANOTHER_WORK],
    );
}

#[test]
fn a_variable_that_is_missing_or_cannot_be_used() {
    let mut ended = OpenSession::new();
    ended.ends();
    let number_of_no_process = ended.number();
    for (variable, value) in [
        (VARIABLE_OF_THE_SESSION, None),
        (VARIABLE_OF_THE_SESSION, Some("x")),
        (ATTENDED, None),
        (ATTENDED, Some("yes")),
        (PROCESS, Some(number_of_no_process.as_str())),
        ("HOME", None),
    ] {
        assert_is_not_sent_after(
            |_, hook| {
                hook.env_remove(variable)
                    .envs(value.map(|value| (variable, value)));
            },
            &[variable],
        );
    }
}

#[test]
fn a_refusal_and_no_server() {
    let refused = LeftSession::answered_with(vec![Reply::of(401, KEY)]);
    assert_eq!(refused.computer.key(), KEY);
    for left in [refused, left_while_nothing_listens()] {
        let line = line_of_a_failure(&left.is_left());

        assert!(!line.contains(KEY), "{line}");
    }
}
