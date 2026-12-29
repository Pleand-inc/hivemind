#![cfg(test)]

use std::process::{Command, Stdio};

use nix::pty::openpty;

use crate::computer::{Computer, PROGRAM};
use crate::processes::output_before_the_longest_wait;
use crate::runs::{ran_with, shell_on};
use crate::server::Reply;
use crate::session_on_the_record::{
    CLAIM, COMPLETE, EMPTY_LIST, NAME, NOTE, OPEN, RELEASE, S, START, SessionOnTheRecord,
    VARIABLE_OF_THE_SESSION, assert_done, done_each, words_of_each_command,
};

fn with_a_closed_input(computer: &Computer, words: &str) -> Command {
    let mut command = shell_on(computer, &format!("exec '{PROGRAM}' work {words} <&-"));
    command.env(VARIABLE_OF_THE_SESSION, S);
    command
}

#[test]
fn a_work_from_its_begin_to_its_end() {
    let session = SessionOnTheRecord::with(vec![
        START.done(),
        NOTE.done(),
        Reply::of(200, EMPTY_LIST),
        COMPLETE.done(),
    ]);
    for words in [
        r#"start move-the-button --what "Move the button to the left""#,
        r#"note move-the-button --progress "The button moved" --waits "a review" --next "Look at the phone" --branch engine:feat/move:it --pr 12"#,
        "list",
        "complete move-the-button",
    ] {
        assert_done(&ran_with(&mut with_a_closed_input(
            &session.computer,
            words,
        )));
    }

    assert_eq!(
        session.said(),
        [
            format!(
                r#"POST /works/{NAME}/start {{"session":"{S}","what":"Move the button to the left"}}"#
            ),
            format!(
                r#"POST /works/{NAME}/note {{"session":"{S}","progress":"The button moved","waits":"a review","next":"Look at the phone","branch":{{"repository":"engine","name":"feat/move:it","pullRequest":12}}}}"#
            ),
            format!("GET /works?session={S} "),
            format!(r#"POST /works/{NAME}/complete {{"session":"{S}"}}"#),
        ]
    );
}

#[test]
fn a_work_that_another_session_is_to_do() {
    const LIFT: &str = "oil-the-lift";
    let session = SessionOnTheRecord::with(
        [OPEN, CLAIM, RELEASE, CLAIM, RELEASE]
            .map(|act| act.done_for(LIFT, S))
            .to_vec(),
    );
    for words in [
        vec!["open", LIFT, "--what", "Oil the lift"],
        vec!["claim", LIFT],
        vec!["release", LIFT, "--next", "Buy oil"],
        vec!["claim", LIFT],
        vec!["release", LIFT],
    ] {
        assert_done(&session.runs(words));
    }

    assert_eq!(
        session.said(),
        [
            format!(r#"POST /works/{LIFT}/open {{"session":"{S}","what":"Oil the lift"}}"#),
            format!(r#"POST /works/{LIFT}/claim {{"session":"{S}"}}"#),
            format!(r#"POST /works/{LIFT}/release {{"session":"{S}","next":"Buy oil"}}"#),
            format!(r#"POST /works/{LIFT}/claim {{"session":"{S}"}}"#),
            format!(r#"POST /works/{LIFT}/release {{"session":"{S}"}}"#),
        ]
    );
}

#[test]
fn nobody_at_the_terminal() {
    let session = SessionOnTheRecord::with(done_each());
    for words in words_of_each_command() {
        let terminal = openpty(None, None).unwrap();
        let started = session
            .command(&words)
            .stdin(terminal.slave)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();

        let output = output_before_the_longest_wait(started);

        assert_eq!(output.status.code(), Some(0), "{words:?}");
    }
}

#[test]
fn one_value_an_empty_one_and_one_that_begins_with_a_hyphen() {
    let session =
        SessionOnTheRecord::with(vec![NOTE.done(), NOTE.done(), NOTE.done(), RELEASE.done()]);
    for words in [
        ["note", NAME, "--waits", ""],
        ["note", NAME, "--next", "- look at the phone"],
        ["note", NAME, "--branch", "engine:feat/move"],
        ["release", NAME, "--next", ""],
    ] {
        assert_done(&session.runs(words));
    }

    assert_eq!(
        session.bodies(),
        [
            r#""waits":"""#,
            r#""next":"- look at the phone""#,
            r#""branch":{"repository":"engine","name":"feat/move"}"#,
            r#""next":"""#,
        ]
        .map(|value| format!(r#"{{"session":"{S}",{value}}}"#))
    );
}

#[test]
fn values_that_look_like_options() {
    let session = SessionOnTheRecord::with(vec![
        START.done_with(r#","organisation":"-Acme""#),
        NOTE.done(),
        RELEASE.done(),
    ]);
    for words in [
        vec![
            "start",
            NAME,
            "--what",
            "- the button",
            "--organisation",
            "-Acme",
        ],
        vec![
            "note",
            NAME,
            "--progress",
            "",
            "--waits",
            "--next",
            "--branch",
            "-engine:-feat",
        ],
        vec!["release", NAME, "--next", "--what"],
    ] {
        assert_done(&session.runs(words));
    }

    assert_eq!(
        session.bodies(),
        [
            r#""what":"- the button","organisation":"-Acme""#,
            r#""progress":"","waits":"--next","branch":{"repository":"-engine","name":"-feat"}"#,
            r#""next":"--what""#,
        ]
        .map(|values| format!(r#"{{"session":"{S}",{values}}}"#))
    );
}
