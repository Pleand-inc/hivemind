#![cfg(test)]

use super::{R, U, Window, first_line_of, passed_on};
use crate::server::Reply;
use crate::session_on_the_record::{EMPTY_LIST, S, assert_holds_each};

#[test]
fn a_session_that_held_a_work() {
    let window = Window::answered_with(vec![Reply::of(
        200,
        r#"{"yours":[{"name":"move-the-button"}],"others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d"}}],"free":[]}"#,
    )]);

    let reminder = window.reminder_of_r_after_s();

    let (before, after) = reminder.split_once(" at 20").unwrap();
    assert_eq!(
        before,
        "This session follows f06b9564 after `/clear`, and holds the works that f06b9564 held.\nThe record of works, as hivemind read it"
    );
    assert_holds_each(
        after,
        &[
            "\nHeld by this session:\n  move-the-button\nHeld by other sessions: 1. Held by no session: 0.",
        ],
    );
}

#[test]
fn two_sessions_of_which_one_held_a_work() {
    let window = Window::answered_with(vec![passed_on()]);
    window.is_cleared_of(S);
    window.is_cleared_of(R);

    let reminder = window.reminder_after_a_clear(U);

    assert_eq!(
        first_line_of(&reminder),
        "This session follows f06b9564 and 1c9d2e7a after `/clear`, and holds the works that they held."
    );
}

#[test]
fn a_session_that_held_nothing() {
    let window = Window::answered_with(vec![Reply::of(200, EMPTY_LIST)]);

    let reminder = window.reminder_of_r_after_s();

    assert!(reminder.starts_with("The record of works, "), "{reminder}");
    assert!(!reminder.contains("f06b9564"), "{reminder}");
}
