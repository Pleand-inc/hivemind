#![cfg(test)]

use std::process::Command;

use super::{R, Window, beginning_after_a_clear, cleared, passed_on, sessions_named_in};
use crate::hook_of_claude_code::ATTENDED;
use crate::leaving_a_session::assert_ends_without_a_word;
use crate::session_on_the_record::S;
use crate::work::W;

type Spoil = fn(&Window, &mut Command, &str);

fn no_person_opened_it(_: &Window, hook: &mut Command, _: &str) {
    hook.env(ATTENDED, "0");
}

fn runs_in_the_cloud(_: &Window, hook: &mut Command, _: &str) {
    hook.env("CLAUDE_CODE_REMOTE", "true");
}

fn a_record_names_it(window: &Window, _: &mut Command, session: &str) {
    window.computer.holds_the_id_of_a_session_of(W, session);
}

const EACH: [Spoil; 3] = [no_person_opened_it, runs_in_the_cloud, a_record_names_it];

#[test]
fn ends_that_leave_no_note() {
    for spoil in EACH {
        let window = Window::answered_with(Vec::new());
        let mut hook = window.hook();
        spoil(&window, &mut hook, S);

        assert_ends_without_a_word(&cleared(S, &mut hook));

        assert_eq!(window.notes(), [""; 0]);
    }
}

#[test]
fn later_sessions_that_follow_none() {
    for spoil in EACH {
        let window = Window::answered_with(vec![passed_on()]);
        window.is_cleared_of(S);
        let mut hook = window.hook();
        spoil(&window, &mut hook, R);

        assert_eq!(
            beginning_after_a_clear(R, &mut hook).ended().status,
            Some(0)
        );

        assert_eq!(sessions_named_in(&window.arrivals()), [""; 0]);
        assert!(window.has_a_note_of(S));
    }
}
