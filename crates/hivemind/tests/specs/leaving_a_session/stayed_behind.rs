#![cfg(test)]

use std::thread;
use std::time::{Duration, Instant};

use super::{assert_ends_without_a_word, left_with, told_the_leaving_of};
use crate::companions::{OpenSession, hook_on};
use crate::computer::give;
use crate::following_a_cleared_session::{FURTHER, R, U, Window, passed_on, sessions_of_a_window};
use crate::runs::Ran;
use crate::server::Reply;
use crate::session_on_the_record::{S, VARIABLE_OF_THE_SESSION, line_of_a_failure};

const THE_LINE_ON_THIS_SESSION: &str = "It is not known whether the works of this session were let go of. The server answered with the status 500. A work that this session holds can stay held. To go on with it, resume this session, or ask another one to take it over by the name of the work.";
const THE_LINE_ON_S: &str = "It is not known whether the works of f06b9564, before `/clear`, were let go of. The server answered with the status 500. A work that such a session holds can stay held. To go on with it, resume that session, or ask another one to take it over by the name of the work.";

fn window_with_notes_of(sessions: &[&str], leavings: Vec<Reply>) -> Window {
    let window = Window::answered_with(leavings);
    for session in sessions {
        window.is_cleared_of(session);
    }
    window
}

fn is_left_by(session: &str, window: &Window) -> Ran {
    left_with(window.hook().env(VARIABLE_OF_THE_SESSION, session))
}

fn leavings_in(window: &Window) -> Vec<String> {
    window
        .server
        .arrivals_since_the_last_look()
        .into_iter()
        .filter(|said| said.contains(r#""left""#))
        .collect()
}

#[test]
fn works_that_did_not_pass_on() {
    let refuses = || Reply::of(500, "");
    let window = window_with_notes_of(&[S], vec![refuses(), refuses()]);
    window.begins_after_a_clear(R);
    window.is_cleared_of(R);
    window.begins_after_a_clear(U);

    assert_ends_without_a_word(&is_left_by(U, &window));

    assert_eq!(leavings_in(&window), [U, R, S].map(told_the_leaving_of));
    assert!(window.has_a_note_of(S) && window.has_a_note_of(R));
}

#[test]
fn works_that_passed_on() {
    let window = window_with_notes_of(&[S], vec![passed_on()]);
    window.begins_after_a_clear(R);

    assert_ends_without_a_word(&is_left_by(R, &window));

    assert_eq!(leavings_in(&window), [told_the_leaving_of(R)]);
}

#[test]
fn a_note_of_another_window() {
    let window = window_with_notes_of(&[S], Vec::new());
    let other = OpenSession::new();
    let mut hook = hook_on(&window.computer, &other.process);

    assert_ends_without_a_word(&left_with(hook.env(VARIABLE_OF_THE_SESSION, R)));

    assert_eq!(leavings_in(&window), [told_the_leaving_of(R)]);
}

#[test]
fn more_notes_than_50() {
    let cleared = sessions_of_a_window(51);
    let names: Vec<_> = cleared.iter().map(String::as_str).collect();
    let window = window_with_notes_of(&names, Vec::new());

    assert_ends_without_a_word(&is_left_by(R, &window));

    let told: Vec<_> = [R]
        .into_iter()
        .chain(names[1..].iter().rev().copied())
        .map(told_the_leaving_of)
        .collect();
    assert_eq!(leavings_in(&window), told);
}

#[test]
fn leavings_that_are_not_taken() {
    let refuses = || Reply::of(500, "");
    let window = window_with_notes_of(&[S, FURTHER], vec![refuses(), refuses(), refuses()]);
    let before = window.bytes_of_the_notes();

    line_of_a_failure(&is_left_by(R, &window));

    assert_eq!(
        leavings_in(&window),
        [R, FURTHER, S].map(told_the_leaving_of)
    );
    assert_eq!(before.len(), 2);
    assert_eq!(window.bytes_of_the_notes(), before);
}

#[test]
fn notes_that_cannot_be_read() {
    let window = window_with_notes_of(&[S], Vec::new());
    give(&window.folder_of_the_notes(), 0o000);

    let ran = is_left_by(R, &window);

    give(&window.folder_of_the_notes(), 0o700);
    assert_ends_without_a_word(&ran);
    assert_eq!(leavings_in(&window), [told_the_leaving_of(R)]);
}

#[test]
fn this_session_alone() {
    let window = window_with_notes_of(&[S], vec![Reply::of(500, ""), Reply::taken()]);

    let line = line_of_a_failure(&is_left_by(R, &window));

    assert_eq!(line, THE_LINE_ON_THIS_SESSION);
}

#[test]
fn the_computer_cannot_send_it_after_a_clear() {
    let window = window_with_notes_of(&[S], Vec::new());
    window
        .computer
        .replace_in_the_settings(r#""take""#, r#""takes""#);

    let line = line_of_a_failure(&is_left_by(R, &window));

    assert!(
        line.starts_with("The works of this session were not let go of."),
        "{line}"
    );
    assert!(!line.contains("f06b9564"), "{line}");
    assert_eq!(leavings_in(&window), Vec::<String>::new());
}

#[test]
fn an_earlier_session_alone() {
    let window = window_with_notes_of(
        &[S, FURTHER],
        vec![Reply::taken(), Reply::taken(), Reply::of(500, "")],
    );

    let line = line_of_a_failure(&is_left_by(R, &window));

    assert_eq!(line, THE_LINE_ON_S);
}

#[test]
fn one_leaving_that_gets_a_404() {
    let window = window_with_notes_of(&[S], vec![Reply::of(404, ""), Reply::of(500, "")]);

    let line = line_of_a_failure(&is_left_by(R, &window));

    assert_eq!(line, THE_LINE_ON_S);
}

#[test]
fn this_session_and_earlier_ones() {
    let window = window_with_notes_of(
        &[S, FURTHER],
        vec![Reply::of(409, ""), Reply::of(500, ""), Reply::of(500, "")],
    );

    let line = line_of_a_failure(&is_left_by(R, &window));

    assert!(
        line.starts_with(
            "It is not known whether the works of this session and of 8b7a6c5d and f06b9564, before `/clear`, were let go of."
        ),
        "{line}"
    );
    assert!(line.contains("409") && !line.contains("500"), "{line}");
}

#[test]
fn a_server_without_leavings_after_a_clear() {
    let not_known = || Reply::of(404, "");
    let window = window_with_notes_of(&[S], vec![not_known(), not_known()]);

    assert_ends_without_a_word(&is_left_by(R, &window));
}

fn assert_that_the_leavings_share_the_wait(leavings: Vec<Reply>) {
    let window = window_with_notes_of(&[S, FURTHER], leavings);
    let began = Instant::now();

    let line = line_of_a_failure(&is_left_by(R, &window));

    let waited = began.elapsed();
    assert!(waited > Duration::from_millis(4900), "{waited:?}");
    assert!(waited < Duration::from_secs(7), "{waited:?}");
    assert!(line.contains("no answer within 5 seconds"), "{line}");
    assert!(line.contains("8b7a6c5d and f06b9564"), "{line}");
    assert_eq!(leavings_in(&window), [R, FURTHER].map(told_the_leaving_of));
}

#[test]
fn earlier_sessions_while_the_server_does_not_answer() {
    thread::scope(|scope| {
        scope.spawn(|| {
            assert_that_the_leavings_share_the_wait(vec![Reply::taken(), Reply::silence()]);
        });
        scope.spawn(|| {
            let slow = Reply::taken_after(Duration::from_secs(2));
            assert_that_the_leavings_share_the_wait(vec![slow, Reply::silence()]);
        });
    });
}
