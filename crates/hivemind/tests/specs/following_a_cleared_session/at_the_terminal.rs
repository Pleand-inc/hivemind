#![cfg(test)]

use super::{R, Window, beginning_after_a_clear, cleared, passed_on, reminder_of};
use crate::server::Reply;
use crate::session_on_the_record::{EMPTY_LIST, S};
use crate::terminal::{HOLDER, TestTerminal, Told, told, told_no_work};

const HOLDS_A_WORK_WITH_A_REQUEST: &str =
    r#"{"yours":[{"name":"move-the-button","request":"Move it"}],"others":[],"free":[]}"#;

fn told_after(following: Reply, list: Reply) -> Vec<Told> {
    let window = Window::answered_with(vec![following]);
    window.server.answers_each_list_with(list);
    let terminal = TestTerminal::new();
    let hook = || {
        let mut hook = window.hook();
        hook.env(HOLDER, terminal.program());
        hook
    };
    cleared(S, &mut hook());
    assert_eq!(terminal.starts(), [""; 0]);

    reminder_of(&beginning_after_a_clear(R, &mut hook()).ended());

    terminal.told()
}

#[test]
fn the_terminal_shows_the_work_that_passed_on() {
    for (list, work) in [
        (
            HOLDS_A_WORK_WITH_A_REQUEST,
            told("Move it", "move-the-button"),
        ),
        (EMPTY_LIST, told_no_work()),
    ] {
        let from_the_following = told_after(Reply::of(200, list), Reply::of(500, ""));
        assert_eq!(from_the_following, [work]);
    }
}

#[test]
fn a_list_that_came_after_the_following() {
    assert_eq!(
        told_after(Reply::of(404, ""), passed_on()),
        [told("", "move-the-button")]
    );
}
