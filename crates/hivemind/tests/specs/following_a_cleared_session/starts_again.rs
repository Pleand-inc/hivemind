#![cfg(test)]

use super::{R, Window, beginning_with, sessions_named_in};
use crate::companions::{OpenSession, hook_on};
use crate::hook_of_claude_code::ATTENDED;
use crate::session_on_the_record::{S, address_at_which_nothing_listens};

const RESUMED: &str = r#","source":"resume""#;

fn assert_that_s_is_followed_no_more(goes_on: impl Fn(&Window)) {
    let window = Window::answered_with(Vec::new());
    let address = window.server.address();
    let elsewhere = address_at_which_nothing_listens();
    window
        .computer
        .replace_in_the_settings(&address, &elsewhere);
    window.reminder_of_r_after_s();
    window
        .computer
        .replace_in_the_settings(&elsewhere, &address);
    assert!(window.has_a_note_of(S));

    goes_on(&window);

    window.is_cleared_of(R);
    assert_eq!(window.sessions_that_the_next_names(), [R]);
}

#[test]
fn the_earlier_conversation_is_resumed_in_another_process() {
    for source in [
        RESUMED,
        r#","source":"startup""#,
        r#","source":"compact""#,
        "",
    ] {
        assert_that_s_is_followed_no_more(|window| {
            let another = OpenSession::new();
            beginning_with(source, S, &mut hook_on(&window.computer, &another.process)).ended();
        });
    }
}

#[test]
fn the_earlier_conversation_is_resumed_in_the_same_process() {
    assert_that_s_is_followed_no_more(|window| {
        beginning_with(RESUMED, S, &mut window.hook()).ended();
    });
}

#[test]
fn the_earlier_conversation_is_resumed_without_a_person() {
    assert_that_s_is_followed_no_more(|window| {
        let another = OpenSession::new();
        let mut hook = hook_on(&window.computer, &another.process);
        beginning_with(RESUMED, S, hook.env(ATTENDED, "0")).ended();
    });
}

#[test]
fn a_session_in_the_cloud_takes_no_note_away() {
    let window = Window::answered_with(Vec::new());
    window.is_cleared_of(S);
    let mut hook = window.hook();

    beginning_with(RESUMED, S, hook.env("CLAUDE_CODE_REMOTE", "true")).ended();

    window.begins_after_a_clear(R);
    assert_eq!(sessions_named_in(&window.arrivals()), [S]);
}
