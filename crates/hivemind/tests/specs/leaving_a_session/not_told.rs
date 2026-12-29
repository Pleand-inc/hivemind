#![cfg(test)]

use std::fs;
use std::process::Command;

use hivemind::requests::SessionStep;

use super::{LeftSession, assert_ends_without_a_word, left_with, told_the_leaving_of};
use crate::computer::Computer;
use crate::hook_of_claude_code::ATTENDED;
use crate::server::Reply;
use crate::session_on_the_record::{PRINTED, S, SESSION_OF_W, VARIABLE_OF_THE_SESSION};
use crate::work::W;

fn assert_is_not_told_after(prepare: impl FnOnce(&Computer, &mut Command)) {
    let left = LeftSession::answered_with(Vec::new());
    let mut hook = left.hook();
    prepare(&left.computer, &mut hook);

    let hook = left_with(&mut hook);

    assert_ends_without_a_word(&hook);
    assert_eq!(left.said(), [""; 0]);
}

#[test]
fn sessions_that_nobody_attends() {
    assert_is_not_told_after(|_, hook| {
        hook.env(ATTENDED, "0");
    });
    assert_is_not_told_after(|_, hook| {
        hook.env("CLAUDE_CODE_REMOTE", "true").env(ATTENDED, "1");
    });
}

#[test]
fn a_session_that_nobody_attends_on_a_computer_that_could_not_tell_it() {
    assert_is_not_told_after(|_, hook| {
        hook.env(ATTENDED, "0").env_remove("HOME");
    });
    assert_is_not_told_after(|computer, hook| {
        hook.env(ATTENDED, "0");
        computer.replace_in_the_settings(r#""take""#, r#""takes""#);
    });
}

#[test]
fn the_session_of_a_work_at_a_terminal() {
    let at_a_terminal = |computer: &Computer, hook: &mut Command| {
        hook.env(VARIABLE_OF_THE_SESSION, SESSION_OF_W);
        computer.holds_the_id_of_a_session_of(W, PRINTED);
    };
    assert_is_not_told_after(at_a_terminal);
    assert_is_not_told_after(|computer, hook| {
        at_a_terminal(computer, hook);
        computer.change_the_record_of(W, |record| {
            record.steps.keep(&SessionStep::WorkCompleted);
        });
    });
    assert_is_not_told_after(|computer, hook| {
        at_a_terminal(computer, hook);
        computer.replace_in_the_settings(r#""take""#, r#""takes""#);
    });
}

#[test]
fn a_computer_that_is_not_set_up() {
    assert_is_not_told_after(|computer, _| fs::remove_dir_all(computer.folder()).unwrap());
    assert_is_not_told_after(|computer, _| fs::remove_file(computer.settings_file()).unwrap());
    assert_is_not_told_after(|computer, _| fs::remove_file(computer.key_file()).unwrap());
    assert_is_not_told_after(|computer, _| {
        fs::remove_file(computer.key_file()).unwrap();
        computer.replace_in_the_settings(r#""take""#, r#""takes""#);
    });
    assert_is_not_told_after(|computer, hook| {
        fs::remove_file(computer.key_file()).unwrap();
        hook.env_remove(ATTENDED);
    });
}

#[test]
fn a_server_without_leavings() {
    let left = LeftSession::answered_with(vec![Reply::of(404, "")]);

    assert_ends_without_a_word(&left.is_left());

    assert_eq!(left.said(), [told_the_leaving_of(S)]);
}
