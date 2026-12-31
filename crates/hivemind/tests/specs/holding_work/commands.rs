#![cfg(test)]

use std::process::{Command, Stdio};

use nix::pty::openpty;

use crate::computer::{Computer, PROGRAM};
use crate::conversation::{assert_sends, session_that_was_told, typed};
use crate::processes::output_before_the_longest_wait;
use crate::runs::{ran_with, shell_on};
use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, EMPTY_LIST, NAME, NOTE, OPEN, RELEASE, RELEASE_WITH_NEXT, REQUEST, S,
    START, SessionOnTheRecord, TICK, UNTICK, VARIABLE_OF_THE_SESSION, added_the_branch,
    assert_done, claimed, done_each, given_back, patched, path_of, path_of_the_holder, put,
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
            put(r#"{"state":"held","what":"Move the button to the left"}"#),
            added_the_branch(r#"{"repository":"engine","name":"feat/move:it","pullRequest":12}"#),
            patched(
                r#"{"progress":"The button moved","waits":"a review","next":"Look at the phone"}"#
            ),
            format!("GET /works?session={S} "),
            patched(r#"{"state":"done"}"#),
        ]
    );
}

#[test]
fn a_work_that_another_session_is_to_do() {
    const LIFT: &str = "oil-the-lift";
    let session = SessionOnTheRecord::with(
        [OPEN, CLAIM, RELEASE_WITH_NEXT, RELEASE, CLAIM, RELEASE]
            .map(|act| act.done_for(LIFT, S))
            .to_vec(),
    );
    for words in [
        vec!["add", LIFT, "--what", "Oil the lift"],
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
            put(r#"{"state":"open","what":"Oil the lift"}"#),
            claimed("{}"),
            patched(r#"{"next":"Buy oil"}"#),
            given_back(),
            claimed("{}"),
            given_back(),
        ]
        .map(|said| said.replace(NAME, LIFT))
    );
}

#[test]
fn a_work_that_is_taken_over() {
    for (options, answered, query) in [
        ("", "", ""),
        (
            " --organization Acme",
            r#","organization":"Acme""#,
            "?organization=Acme",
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
                r#"PUT {}{query} {{"said":"take over move-the-button"}}"#,
                path_of_the_holder(S)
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
            put(
                r#"{"state":"held","what":"Move the button","request":"Move it, and look at the phone","parts":["Move it","Look at the phone"]}"#
            ),
            format!(r#"PATCH {} {{"done":true}}"#, path_of("/parts/2")),
            format!(r#"PATCH {} {{"done":false}}"#, path_of("/parts/2")),
            patched(
                r#"{"request":"Move it, look at the phone, tell Ada","parts":["Tell Ada","Move it"]}"#
            ),
            patched(r#"{"request":"Move it"}"#),
            patched(r#"{"parts":["Move it"]}"#),
        ]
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
            "add",
            "oil-the-lift",
            "--what",
            "Oil the lift",
            "--request",
            "It squeaks, oil it",
        ],
        vec![
            "add",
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
                r#"{"state":"open","what":"Oil the lift","request":"It squeaks, oil it"}"#
            ),
            (
                "air-the-attic",
                r#"{"state":"open","what":"Air it","request":"Air the attic","parts":["Open the window"]}"#
            ),
        ]
        .map(|(name, body)| put(body).replace(NAME, name))
    );
}

#[test]
fn a_work_for_a_person() {
    const LIFT: &str = "oil-the-lift";
    for (options, answered, query, body) in [
        (
            &["--what", "Oil the lift", "--for", "Ada Park"][..],
            r#","for":"Ada Park""#,
            "",
            r#"{"state":"open","what":"Oil the lift","for":"Ada Park"}"#,
        ),
        (
            &[
                "--for",
                "-ada",
                "--what",
                "Oil the lift",
                "--request",
                "It squeaks",
                "--part",
                "Oil it",
                "--organization",
                "Acme",
            ],
            r#","for":"-ada","organization":"Acme","request":"It squeaks","parts":[{"text":"Oil it","done":false}]"#,
            "&organization=Acme",
            r#"{"state":"open","what":"Oil the lift","request":"It squeaks","parts":["Oil it"],"for":"-ada"}"#,
        ),
    ] {
        let answer = OPEN.answer_with(answered).replace(NAME, LIFT);
        let session = SessionOnTheRecord::with(vec![Reply::of(200, &answer)]);

        assert_done(&session.runs([&["add", LIFT], options].concat()));

        assert_eq!(
            session.said(),
            [format!("PUT {}{query} {body}", path_of("")).replace(NAME, LIFT)]
        );
    }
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
    let session = SessionOnTheRecord::with(
        [NOTE, NOTE, NOTE, RELEASE_WITH_NEXT, RELEASE]
            .map(Act::done)
            .to_vec(),
    );
    for words in [
        ["note", NAME, "--waits", ""],
        ["note", NAME, "--next", "- look at the phone"],
        ["note", NAME, "--branch", "engine:feat/move"],
        ["release", NAME, "--next", ""],
    ] {
        assert_done(&session.runs(words));
    }

    assert_eq!(
        session.said(),
        [
            patched(r#"{"waits":""}"#),
            patched(r#"{"next":"- look at the phone"}"#),
            added_the_branch(r#"{"repository":"engine","name":"feat/move"}"#),
            patched(r#"{"next":""}"#),
            given_back(),
        ]
    );
}

#[test]
fn values_that_look_like_options() {
    let session = SessionOnTheRecord::with(vec![
        START.done_with(r#","organization":"-Acme""#),
        NOTE.done(),
        NOTE.done(),
        RELEASE_WITH_NEXT.done(),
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
        session.said(),
        [
            put(r#"{"state":"held","what":"- the button"}"#).replace(" {", "&organization=-Acme {"),
            added_the_branch(r#"{"repository":"-engine","name":"-feat"}"#),
            patched(r#"{"progress":"","waits":"--next"}"#),
            patched(r#"{"next":"--what"}"#),
            given_back(),
            patched(r#"{"request":"--part","parts":["- the button","--request"]}"#),
            patched(r#"{"progress":"--waits"}"#),
        ]
    );
}
