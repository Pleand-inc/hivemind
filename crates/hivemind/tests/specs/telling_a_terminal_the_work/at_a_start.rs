#![cfg(test)]

use std::process::Command;

use super::{MOVE_IT, Tab, list_with, the_work_with, told_move_it};
use crate::hook_of_claude_code::assert_done;
use crate::runs::start_with;
use crate::server::Reply;
use crate::session_on_the_record::{S, SESSION_OF_W, VARIABLE_OF_THE_SESSION};
use crate::terminal::{Told, told_no_work};

const SOURCES: [&str; 6] = [
    "startup",
    "resume",
    "clear",
    "compact",
    "fork",
    "a-word-that-no-documentation-names",
];

fn starts_after(source: &str, hook: &mut Command) {
    let input = format!(r#"{{"hook_event_name":"SessionStart","source":"{source}"}}"#);
    assert_done(&start_with(&input, hook).ended());
}

fn assert_told_at_each_start(list: &str, told: &Told) {
    for source in SOURCES {
        let tab = Tab::whose_list_is(list);

        starts_after(source, &mut tab.hook());

        assert_eq!(
            tab.terminal.told().iter().collect::<Vec<_>>(),
            [told],
            "{source}"
        );
        assert_eq!(
            tab.requests(),
            [format!("GET /works?session={S} ")],
            "{source}"
        );
    }
}

#[test]
fn one_work() {
    let list = list_with(&the_work_with(MOVE_IT), "");
    assert_told_at_each_start(&list, &told_move_it());
}

#[test]
fn no_work() {
    assert_told_at_each_start(&list_with("", ""), &told_no_work());
}

#[test]
fn a_server_that_says_that_it_read_every_place() {
    let tab = Tab::whose_list_is(&list_with("", r#","notRead":[]"#));

    starts_after("startup", &mut tab.hook());

    assert_eq!(tab.terminal.told(), [told_no_work()]);
}

#[test]
fn the_session_after_a_clear() {
    let tab = Tab::whose_list_is(&list_with(&the_work_with(MOVE_IT), ""));
    starts_after("startup", &mut tab.hook());
    tab.start
        .session
        .server
        .answers_each_list_with(Reply::of(200, &list_with("", "")));

    let mut hook = tab.hook();
    starts_after("clear", hook.env(VARIABLE_OF_THE_SESSION, SESSION_OF_W));

    assert_eq!(tab.terminal.told(), [told_move_it(), told_no_work()]);
}

#[test]
fn a_session_whose_works_were_let_go_of() {
    let tab = Tab::whose_list_is(
        r#"{"yours":[],"others":[],"free":[{"name":"move-the-button","request":"Move it","wasYours":true}]}"#,
    );

    starts_after("resume", &mut tab.hook());

    assert_eq!(tab.terminal.told(), [told_no_work()]);
}

#[test]
fn one_work_beside_a_place_that_was_not_read() {
    let tab = Tab::whose_list_is(&list_with(
        &the_work_with(MOVE_IT),
        r#","notRead":["Acme"]"#,
    ));

    starts_after("startup", &mut tab.hook());

    assert_eq!(tab.terminal.told(), [told_move_it()]);
}
