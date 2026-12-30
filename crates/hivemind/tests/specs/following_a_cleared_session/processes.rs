#![cfg(test)]

use std::fs;

use hivemind::cleared_sessions;
use hivemind::identifier::Identifier;
use hivemind::process::Process;

use super::{
    FURTHER, R, U, Window, beginning_after_a_clear, cleared, followed, passed_on, sessions_named_in,
};
use crate::companions::{OpenSession, hook_on};
use crate::session_on_the_record::S;

#[test]
fn two_terminals() {
    let window = Window::answered_with(vec![passed_on(), passed_on()]);
    let another = OpenSession::new();
    let hook_in_another = || hook_on(&window.computer, &another.process);
    window.is_cleared_of(S);
    cleared(R, &mut hook_in_another());

    window.begins_after_a_clear(U);
    beginning_after_a_clear(FURTHER, &mut hook_in_another()).ended();

    assert_eq!(
        window.arrivals(),
        [followed(U, &[S]), followed(FURTHER, &[R])]
    );
}

#[test]
fn the_number_of_a_process_that_is_gone() {
    let window = Window::answered_with(vec![passed_on(), passed_on()]);
    let process = &window.open.process;
    for gone in [
        Process {
            began: process.began + 1,
            ..process.clone()
        },
        Process {
            boot: Some("another".to_owned()),
            ..process.clone()
        },
    ] {
        cleared_sessions::keep(&window.computer.own(), gone, &Identifier::of(S).unwrap()).unwrap();

        window.begins_after_a_clear(R);

        assert_eq!(sessions_named_in(&window.arrivals()), [""; 0]);
        assert_eq!(window.notes(), [""; 0]);
    }
}

#[test]
fn another_file_in_the_folder() {
    let window = Window::answered_with(vec![passed_on()]);
    window.is_cleared_of(S);
    fs::write(window.folder_of_the_notes().join("readme"), "x").unwrap();

    window.begins_after_a_clear(R);

    assert_eq!(window.arrivals(), [followed(R, &[S])]);
    assert_eq!(window.notes(), ["readme"]);
}
