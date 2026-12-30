#![cfg(test)]

use super::{R, U, Window, beginning_after_a_clear, cleared, followed, passed_on, reminder_of};
use crate::companions::{OpenSession, hook_on};
use crate::hook_of_claude_code::ATTENDED;
use crate::leaving_a_session::assert_ends_without_a_word;
use crate::server::Reply;
use crate::session_on_the_record::{EMPTY_LIST, S, assert_holds_each};

#[test]
fn a_session_after_clear() {
    for (list, group) in [
        (passed_on(), "Held by this session:\n  move-the-button\n"),
        (
            Reply::of(200, EMPTY_LIST),
            "Held by this session:\n  none\n",
        ),
    ] {
        let window = Window::answered_with(vec![list]);

        let reminder = window.reminder_of_r_after_s();

        assert_holds_each(&reminder, &[group]);
        assert_eq!(window.arrivals(), [followed(R, &[S])]);
    }
}

#[test]
fn a_session_through_a_bridge() {
    let window = Window::answered_with(vec![passed_on()]);
    let open = OpenSession::with_the_arguments(&["--sdk-url", "https://bridge.example/s/1"]);
    let hook = || {
        let mut hook = hook_on(&window.computer, &open.process);
        hook.env(ATTENDED, "0");
        hook
    };

    assert_ends_without_a_word(&cleared(S, &mut hook()));
    reminder_of(&beginning_after_a_clear(R, &mut hook()).ended());

    assert_eq!(window.arrivals(), [followed(R, &[S])]);
}

#[test]
fn one_clear_after_the_other() {
    let window = Window::answered_with(vec![passed_on(), passed_on()]);

    window.reminder_of_r_after_s();
    window.is_cleared_of(R);
    window.begins_after_a_clear(U);

    assert_eq!(window.arrivals(), [followed(R, &[S]), followed(U, &[R])]);
}
