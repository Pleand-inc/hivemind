#![cfg(test)]

use std::fs;

use crate::companions::OpenSession;
use crate::computer::Computer;
use crate::hook_of_claude_code::assert_done;
use crate::hook_of_claude_code::shown::second_named_by;
use crate::server::Reply;
use crate::session::answered_with;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{ListedSession, R, Window, listed, listed_with};
use crate::timed_rounds::moment_at;
use crate::work::KEY;

const SECOND: u64 = 10_000;

fn lines_on_the_signs_on(computer: &Computer) -> Vec<String> {
    let shown = computer.runs_the_hook_command("show");
    assert_done(&shown);
    shown
        .output
        .lines()
        .filter(|line| line.starts_with("signs"))
        .map(str::to_owned)
        .collect()
}

fn assert_that_the_line_is_of_the_second(second: u64, held: &[&str], computer: &Computer) {
    let lines = lines_on_the_signs_on(computer);
    let [line] = &lines[..] else {
        panic!("{lines:?}")
    };
    let parts: Vec<_> = line.split('\t').collect();
    let ["signs", time, met] = parts[..] else {
        panic!("{parts:?}")
    };
    assert_eq!(second_named_by(time), moment_at(second).by_the_day);
    for part in held {
        assert!(met.contains(part), "{part}: {met}");
    }
    for unsaid in ["unknown path", "Move the button", KEY, S] {
        assert!(!met.contains(unsaid), "{unsaid}: {met}");
    }
}

fn assert_that_a_look_shows(held: &[&str], listed: ListedSession) {
    let mut signs = listed.timed();
    signs.window.is_looked_at(SECOND);

    assert_that_the_line_is_of_the_second(SECOND, held, &signs.session.computer);
}

#[test]
fn what_the_signs_met() {
    assert_that_a_look_shows(&["server took the sign"], ListedSession::new());
    for (reply, held) in [
        (Reply::of(404, r#"{"error":"unknown path"}"#), "404"),
        (Reply::closed(), "gave no answer"),
    ] {
        assert_that_a_look_shows(&[held], ListedSession::answered_with(vec![reply]));
    }

    let without_a_key = ListedSession::new();
    fs::remove_file(without_a_key.session.computer.key_file()).unwrap();
    assert_that_a_look_shows(&["hivemind key set"], without_a_key);

    let with_an_unknown_key = ListedSession::new();
    let computer = &with_an_unknown_key.session.computer;
    computer.replace_in_the_settings(r#""signs""#, r#""signals""#);
    let settings = computer.settings_file();
    assert_that_a_look_shows(
        &[settings.to_str().unwrap(), r#""signals""#],
        with_an_unknown_key,
    );

    let whose_list_fails = ListedSession::new();
    whose_list_fails.session.agent.lists_with("exit 1");
    assert_that_a_look_shows(&["program of the list failed"], whose_list_fails);

    let not_in_the_list = ListedSession::new();
    let another = OpenSession::new();
    not_in_the_list
        .session
        .agent
        .keeps_as_the_list(&[listed_with(
            r#","name":"Move the button","status":"idle""#,
            R,
            &another.process,
        )]);
    assert_that_a_look_shows(&["does not name the session"], not_in_the_list);
}

#[test]
fn two_sessions() {
    let mut signs = ListedSession::answered_with(answered_with(&[204, 500])).timed();
    let mut second = Window::on(&signs.session.computer, OpenSession::new());
    signs.session.agent.keeps_as_the_list(&[
        listed("idle", S, &signs.window.open.process),
        listed("idle", R, &second.open.process),
    ]);

    signs.window.is_looked_at(SECOND);
    second.is_looked_at(SECOND + 3);

    assert_that_the_line_is_of_the_second(SECOND + 3, &["500"], &signs.session.computer);
}

#[test]
fn the_signs_are_off() {
    let mut signs = ListedSession::new().timed();
    signs.window.is_looked_at(SECOND);

    signs.session.computer.tells_no_signs();

    assert_eq!(
        lines_on_the_signs_on(&signs.session.computer),
        ["signs\toff"]
    );
}
