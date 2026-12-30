#![cfg(test)]

use std::thread;

use super::{R, Window, passed_on, reminder_of, sessions_named_in, sessions_of_a_window};
use crate::server::Reply;

fn window_after_a_clear_of(sessions: &[String], answer: Reply) -> Window {
    let window = Window::answered_with(vec![answer]);
    for session in sessions {
        window.is_cleared_of(session);
    }
    window
}

fn assert_that_the_last_50_go_first(answer: Reply, left_for_the_next: usize) {
    let cleared = sessions_of_a_window(51);
    let window = window_after_a_clear_of(&cleared, answer);

    let reminder = reminder_of(&window.begins_after_a_clear(R));

    assert_eq!(sessions_named_in(&window.arrivals()), cleared[1..]);
    assert!(!reminder.contains("00000001"), "{reminder}");
    assert!(window.has_a_note_of(&cleared[0]));
    window.is_cleared_of(R);
    let mut next = cleared[..left_for_the_next].to_vec();
    if left_for_the_next == cleared.len() {
        next.drain(..2);
    }
    next.push(R.to_owned());
    assert_eq!(window.sessions_that_the_next_names(), next);
}

#[test]
fn notes_of_51_sessions() {
    thread::scope(|scope| {
        for (answer, left_for_the_next) in [
            (passed_on(), 1),
            (Reply::of(409, ""), 1),
            (Reply::of(500, ""), 51),
        ] {
            scope.spawn(move || assert_that_the_last_50_go_first(answer, left_for_the_next));
        }
    });
}

#[test]
fn notes_of_50_sessions() {
    let cleared = sessions_of_a_window(50);
    let window = window_after_a_clear_of(&cleared, passed_on());

    window.begins_after_a_clear(R);

    assert_eq!(sessions_named_in(&window.arrivals()), cleared);
}
