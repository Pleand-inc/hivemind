#![cfg(test)]

use super::{R, U, Window, sessions_named_in};
use crate::companions::quick_companion_on;
use crate::quick_watcher::{said_in, seconds};
use crate::runs::{ran_with, start};
use crate::server::ASKED_FOR_A_WORK;
use crate::session_on_the_record::{S, command_in_the_session, words_of_each_command};

#[test]
fn commands_while_a_note_is_there() {
    let window = Window::answered_with(Vec::new());
    window.is_cleared_of(S);

    for words in words_of_each_command() {
        ran_with(&mut command_in_the_session(R, &window.computer, words));
    }
    for act in ["show", "add", "remove"] {
        assert_eq!(window.computer.runs_the_hook_command(act).status, Some(0));
    }

    assert_eq!(sessions_named_in(&window.arrivals()), [""; 0]);
    window.begins_after_a_clear(U);
    assert_eq!(sessions_named_in(&window.arrivals()), [S]);
}

#[test]
fn a_companion_while_a_note_is_there() {
    let window = Window::answered_with(Vec::new());
    window
        .computer
        .replace_in_the_settings(r#""take":false"#, r#""take":true"#);
    window
        .computer
        .replace_in_the_settings(r#""/nowhere""#, &format!("{:?}", window.computer.home()));
    window.is_cleared_of(S);
    let companion = start(&mut quick_companion_on(
        &window.computer,
        &window.open.process,
    ));

    let arrivals = window.server.arrivals_within(seconds(45));

    companion.killed();
    let said = said_in(&arrivals);
    assert!(said.contains(&ASKED_FOR_A_WORK), "{said:?}");
    assert!(
        !said.iter().any(|said| said.contains("\"earlier\"")),
        "{said:?}"
    );
    assert!(window.has_a_note_of(S));
}
