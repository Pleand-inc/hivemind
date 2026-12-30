#![cfg(test)]

use std::process::{Command, Stdio};

use nix::pty::openpty;

use crate::computer::{Computer, PROGRAM};
use crate::conversation::{assert_sends, session_that_was_told, typed};
use crate::processes::output_before_the_longest_wait;
use crate::runs::{ran_with, shell_on};
use crate::server::Reply;
use crate::session_on_the_record::{
    CLAIM, COMPLETE, EMPTY_LIST, NAME, NOTE, OPEN, RELEASE, REQUEST, S, START, SessionOnTheRecord,
    TICK, UNTICK, VARIABLE_OF_THE_SESSION, assert_done, body_with, done_each,
    words_of_each_command,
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
fn a_work_that_is_taken_over() {
    for (options, answered, sent) in [
        ("", "", ""),
        (
            " --organization Acme",
            r#","organization":"Acme""#,
            r#","organization":"Acme""#,
        ),
    ] {
        let session = SessionOnTheRecord::with(vec![CLAIM.done_with(answered)]);

        let ran = ran_with(&mut with_a_closed_input(
            &session.computer,
            &format!(r#"claim move-the-button --said "take over move-the-button"{options}"#),
        ));

        assert_done(&ran);
        assert!(
            ran.output
                .starts_with("Held by this session:\n  move-the-button\n"),
            "{}",
            ran.output
        );
        assert_eq!(
            session.said(),
            [format!(
                "POST /works/{NAME}/claim {}",
                body_with(&format!(r#""said":"take over move-the-button"{sent}"#))
            )]
        );
    }
}

#[test]
fn words_of_a_person_that_look_like_an_option() {
    assert_sends(
        session_that_was_told(&[typed("--next move-the-button is yours, take it over")]),
        "--next move-the-button is yours",
    );
}

#[test]
fn a_work_with_its_request() {
    let requested =
        [
            r#","request":"Move it, look at the phone, tell Ada","parts":[{"text":"Tell Ada","done":false},{"text":"Move it","done":false}]"#,
            r#","request":"Move it""#,
            r#","parts":[{"text":"Move it","done":false}]"#,
        ]
        .map(|request| REQUEST.done_with_the_request(request));
    let not_done =
        r#","parts":[{"text":"Move it","done":false},{"text":"Look at the phone","done":false}]"#;
    let session = SessionOnTheRecord::with(
        [
            vec![
                START.done(),
                TICK.done(),
                UNTICK.done_with_the_request(not_done),
            ],
            requested.to_vec(),
        ]
        .concat(),
    );
    for words in [
        r#"start move-the-button --what "Move the button" --request "Move it, and look at the phone" --part "Move it" --part "Look at the phone""#,
        "tick move-the-button 2",
        "untick move-the-button 2",
        r#"request move-the-button --request "Move it, look at the phone, tell Ada" --part "Tell Ada" --part "Move it""#,
        r#"request move-the-button --request "Move it""#,
        r#"request move-the-button --part "Move it""#,
    ] {
        assert_done(&ran_with(&mut with_a_closed_input(
            &session.computer,
            words,
        )));
    }

    assert_eq!(
        session.said(),
        [
            (
                "start",
                r#""what":"Move the button","request":"Move it, and look at the phone","parts":["Move it","Look at the phone"]"#
            ),
            ("tick", r#""part":2"#),
            ("untick", r#""part":2"#),
            (
                "request",
                r#""request":"Move it, look at the phone, tell Ada","parts":["Tell Ada","Move it"]"#
            ),
            ("request", r#""request":"Move it""#),
            ("request", r#""parts":["Move it"]"#),
        ]
        .map(|(word, values)| format!("POST /works/{NAME}/{word} {}", body_with(values)))
    );
}

#[test]
fn a_request_for_another_session() {
    let session = SessionOnTheRecord::with(vec![
        OPEN.done_for("oil-the-lift", S),
        OPEN.done_for("air-the-attic", S),
    ]);
    for words in [
        vec![
            "open",
            "oil-the-lift",
            "--what",
            "Oil the lift",
            "--request",
            "It squeaks, oil it",
        ],
        vec![
            "open",
            "air-the-attic",
            "--what",
            "Air it",
            "--part",
            "Open the window",
            "--request",
            "Air the attic",
        ],
    ] {
        assert_done(&session.runs(words));
    }

    assert_eq!(
        session.said(),
        [
            (
                "oil-the-lift",
                r#""what":"Oil the lift","request":"It squeaks, oil it""#
            ),
            (
                "air-the-attic",
                r#""what":"Air it","request":"Air the attic","parts":["Open the window"]"#
            ),
        ]
        .map(|(name, values)| format!("POST /works/{name}/open {}", body_with(values)))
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
        .map(body_with)
    );
}

#[test]
fn values_that_look_like_options() {
    let session = SessionOnTheRecord::with(vec![
        START.done_with(r#","organization":"-Acme""#),
        NOTE.done(),
        RELEASE.done(),
        REQUEST.done_with_the_request(
            r#","request":"--part","parts":[{"text":"- the button","done":false},{"text":"--request","done":false}]"#,
        ),
        NOTE.done(),
    ]);
    for words in [
        vec![
            "start",
            NAME,
            "--what",
            "- the button",
            "--organization",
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
        vec![
            "request",
            NAME,
            "--request",
            "--part",
            "--part",
            "- the button",
            "--part",
            "--request",
        ],
        vec!["note", NAME, "--progress", "--waits"],
    ] {
        assert_done(&session.runs(words));
    }

    assert_eq!(
        session.bodies(),
        [
            r#""what":"- the button","organization":"-Acme""#,
            r#""progress":"","waits":"--next","branch":{"repository":"-engine","name":"-feat"}"#,
            r#""next":"--what""#,
            r#""request":"--part","parts":["- the button","--request"]"#,
            r#""progress":"--waits""#,
        ]
        .map(body_with)
    );
}
