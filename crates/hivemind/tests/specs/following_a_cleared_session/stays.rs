#![cfg(test)]

use std::fs;
use std::thread;

use tempfile::TempDir;

use super::{
    FURTHER, HOLDS_MOVE_THE_BUTTON, R, U, Window, asked_for_the_works_of, beginning_after_a_clear,
    beginning_with, first_line_of, followed, passed_on, reminder_of, sessions_named_in,
};
use crate::agent::TestAgent;
use crate::companions::hook_of;
use crate::hook_of_claude_code::a_hivemind_whose_companion_is_slow;
use crate::processes::LONGEST_WAIT;
use crate::requests_to_the_server::redirects::redirect;
use crate::runs::Started;
use crate::server::{Reply, Then, answer};
use crate::session_on_the_record::{S, assert_holds_each};

struct AnswerThatWaits {
    window: Window,
    hook: Started,
    folder: TempDir,
}

impl AnswerThatWaits {
    fn to_r_after_s(status: u16, body: &str) -> Self {
        let folder = TempDir::new().unwrap();
        let window = Window::answered_with(vec![
            Reply {
                at_once: Vec::new(),
                then: Then::OnceThereIs(folder.path().join("go"), answer(status, body)),
            },
            passed_on(),
        ]);
        window.is_cleared_of(S);
        let hook = window.starts_after_a_clear(R);
        assert_eq!(window.server.next_arrival(), followed(R, &[S]));
        Self {
            window,
            hook,
            folder,
        }
    }

    fn arrives(self) -> Window {
        fs::write(self.folder.path().join("go"), "").unwrap();
        reminder_of(&self.hook.ended());
        self.window
    }
}

#[test]
fn a_following_that_was_taken() {
    let window = Window::answered_with(vec![passed_on()]);

    window.reminder_of_r_after_s();

    assert_eq!(window.arrivals(), [followed(R, &[S])]);
    assert_eq!(window.notes(), [""; 0]);
}

#[test]
fn a_following_that_was_refused() {
    let window = Window::answered_with(vec![Reply::of(409, ""), passed_on()]);
    window.is_cleared_of(S);
    window.is_cleared_of(R);

    window.begins_after_a_clear(U);

    assert_eq!(sessions_named_in(&window.arrivals()), [S, R]);
    assert_eq!(window.notes(), [""; 0]);
    window.is_cleared_of(U);
    let reminder = window.reminder_after_a_clear(FURTHER);
    assert_eq!(window.arrivals(), [followed(FURTHER, &[U])]);
    for session in ["f06b9564", "1c9d2e7a"] {
        assert!(!reminder.contains(session), "{reminder}");
    }
}

fn assert_that_the_next_names_both_after(answer: Reply) {
    let window = Window::answered_with(vec![answer]);
    window.reminder_of_r_after_s();
    window.is_cleared_of(R);

    assert_eq!(window.sessions_that_the_next_names(), [S, R]);
}

#[test]
fn followings_that_were_neither_taken_nor_refused() {
    let without_a_place =
        HOLDS_MOVE_THE_BUTTON.replace(r#""free":[]"#, r#""free":[],"notRead":["Acme"]"#);
    thread::scope(|scope| {
        for answer in [
            Reply::of(500, ""),
            Reply::of(401, ""),
            Reply::of(403, ""),
            Reply::of(404, ""),
            redirect(307, "https://elsewhere.example/works"),
            Reply::of(200, "{}"),
            Reply::of(200, &without_a_place),
            Reply::closed(),
            Reply::silence(),
        ] {
            scope.spawn(|| assert_that_the_next_names_both_after(answer));
        }
    });
}

#[test]
fn a_following_that_was_not_sent() {
    let window = Window::answered_with(Vec::new());
    let computer = &window.computer;
    computer.replace_in_the_settings(r#""take""#, r#""takes":true,"take""#);
    window.reminder_of_r_after_s();
    computer.replace_in_the_settings(r#""takes":true,"take""#, r#""take""#);
    window.is_cleared_of(R);

    assert_eq!(window.sessions_that_the_next_names(), [S, R]);
}

#[test]
fn a_second_clear_while_the_first_start_waits() {
    let window = Window::answered_with(vec![Reply::silence()]);
    window.is_cleared_of(S);
    let hook = window.starts_after_a_clear(R);
    assert_eq!(window.server.next_arrival(), followed(R, &[S]));

    window.is_cleared_of(R);
    hook.ended_by_the_signal_15();

    assert_eq!(window.sessions_that_the_next_names(), [S, R]);
}

#[test]
fn an_answer_after_the_second_clear() {
    for (status, body) in [(200, HOLDS_MOVE_THE_BUTTON), (409, "")] {
        let waiting = AnswerThatWaits::to_r_after_s(status, body);
        waiting.window.is_cleared_of(R);

        let window = waiting.arrives();

        assert!(!window.has_a_note_of(S), "{status}");
        assert!(window.has_a_note_of(R), "{status}");
        assert_eq!(window.sessions_that_the_next_names(), [R], "{status}");
    }
}

#[test]
fn the_hook_is_ended_after_a_refusal() {
    let window = Window::answered_with(vec![Reply::of(409, ""), Reply::of(409, "")]);
    window.server.answers_each_list_with(Reply::silence());
    window.is_cleared_of(S);
    let hook = window.starts_after_a_clear(R);
    window
        .server
        .arrivals_until(&asked_for_the_works_of(R), LONGEST_WAIT);

    hook.ended_by_the_signal_15();

    window
        .server
        .answers_each_list_with(Reply::of(200, HOLDS_MOVE_THE_BUTTON));
    window.is_cleared_of(R);
    let reminder = window.reminder_after_a_clear(U);
    assert_eq!(sessions_named_in(&window.arrivals()), [S, R]);
    assert_holds_each(first_line_of(&reminder), &["f06b9564", "1c9d2e7a"]);
}

#[test]
fn the_earlier_session_is_cleared_once_more_meanwhile() {
    for (status, body) in [(200, HOLDS_MOVE_THE_BUTTON), (409, "")] {
        let waiting = AnswerThatWaits::to_r_after_s(status, body);
        beginning_with(r#","source":"resume""#, S, &mut waiting.window.hook()).ended();
        assert_eq!(waiting.window.notes(), [""; 0]);
        waiting.window.is_cleared_of(S);

        let window = waiting.arrives();

        assert_eq!(window.sessions_that_the_next_names(), [S], "{status}");
    }
}

#[test]
fn a_second_clear_before_the_first_start_looked_for_notes() {
    let window = Window::answered_with(vec![passed_on(), passed_on()]);
    let agent = TestAgent::that_starts_a_session();
    let hivemind = a_hivemind_whose_companion_is_slow(&agent);
    window.is_cleared_of(S);
    let hook = beginning_after_a_clear(
        R,
        &mut hook_of(&hivemind, &window.computer, &window.open.process),
    );
    agent.told("began");

    window.is_cleared_of(R);
    assert_eq!(window.arrivals(), [""; 0]);
    hook.ended();

    assert_eq!(window.arrivals(), [followed(R, &[S])]);
    assert_eq!(window.sessions_that_the_next_names(), [R]);
}
