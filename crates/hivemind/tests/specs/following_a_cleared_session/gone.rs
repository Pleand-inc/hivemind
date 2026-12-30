#![cfg(test)]

use std::fs;

use super::{FURTHER, R, U, Window, cleared, sessions_named_in};
use crate::companions::{OpenSession, hook_on};
use crate::server::Reply;
use crate::session_on_the_record::S;

fn is_cleared_in(open: &OpenSession, window: &Window, session: &str) {
    cleared(session, &mut hook_on(&window.computer, &open.process));
}

#[test]
fn notes_that_were_not_written_whole() {
    let window = Window::answered_with(Vec::new());
    window.is_cleared_of(U);
    let gone = OpenSession::new().process.clone();
    let there = &window.open.process;
    let name = |number: u32, began: u64| format!("{number}-{began}-{S}");
    let of_one_that_is_there = name(there.number, there.began);
    for file in [
        name(gone.number, gone.began),
        name(gone.number, gone.began) + ".new",
        of_one_that_is_there.clone(),
    ] {
        fs::write(window.folder_of_the_notes().join(file), "").unwrap();
    }

    window.begins_after_a_clear(R);

    assert_eq!(sessions_named_in(&window.arrivals()), [U]);
    let left = window.notes();
    assert!(left.contains(&of_one_that_is_there), "{left:?}");
    assert!(
        !left
            .iter()
            .any(|name| name.starts_with(&format!("{}-", gone.number))),
        "{left:?}"
    );
}

#[test]
fn notes_that_were_left_behind() {
    let window = Window::answered_with(vec![Reply::of(500, "")]);
    let [mut gone, there] = [OpenSession::new(), OpenSession::new()];
    is_cleared_in(&gone, &window, S);
    gone.ends();
    is_cleared_in(&there, &window, U);
    window.is_cleared_of(FURTHER);

    window.begins_after_a_clear(R);

    assert_eq!(sessions_named_in(&window.arrivals()), [FURTHER]);
    assert!(!window.has_a_note_of(S));
    assert!(window.has_a_note_of(U));
    assert!(window.has_a_note_of(FURTHER));
}

#[test]
fn nothing_to_follow() {
    let window = Window::answered_with(Vec::new());
    let mut gone = OpenSession::new();
    is_cleared_in(&gone, &window, S);
    gone.ends();

    window.begins_after_a_clear(R);

    assert_eq!(window.notes(), [""; 0]);
    assert_eq!(sessions_named_in(&window.arrivals()), [""; 0]);
}
