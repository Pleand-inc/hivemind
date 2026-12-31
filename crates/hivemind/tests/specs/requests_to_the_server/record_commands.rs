#![cfg(test)]

use std::env::consts::OS;
use std::fs;
use std::process::{self, Command};

use serde::Deserialize;

use crate::conversation::{conversation_of, in_json, keep, typed};
use crate::runs::start_with;
use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, NAME, NOTE, OPEN, RELEASE, RELEASE_WITH_NEXT, REQUEST,
    REQUESTS_OF_THE_COMMANDS, S, START, SessionOnTheRecord, TICK, UNTICK, added_the_branch,
    assert_done, both_done, claimed, done_each, given_back, patched, path_of, path_of_the_holder,
    put, words_of_each_command,
};

#[derive(Deserialize)]
struct Requested {
    request: String,
    parts: Vec<String>,
}

#[derive(Deserialize)]
struct NotedProgress {
    progress: String,
}

fn said_with(act: Act, more: &[&str], answered: &str) -> String {
    let session = SessionOnTheRecord::with(vec![act.done_with(answered)]);
    assert_done(&session.runs(act.words_with(more)));
    session.said().concat()
}

fn said_after(replies: Vec<Reply>, words: &[String]) -> Vec<String> {
    let session = SessionOnTheRecord::with(replies);
    assert_done(&session.runs(words));
    session.said()
}

pub fn output_of(program: &str, arguments: &[&str]) -> String {
    let output = Command::new(program).args(arguments).output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn each_command() {
    const WHAT: &str = r#","what":"Move the button to the left""#;
    for (act, sent) in [
        (START, put(&format!(r#"{{"state":"held"{WHAT}}}"#))),
        (OPEN, put(&format!(r#"{{"state":"open"{WHAT}}}"#))),
        (CLAIM, claimed("{}")),
        (RELEASE, given_back()),
        (COMPLETE, patched(r#"{"state":"done"}"#)),
    ] {
        assert_eq!(said_with(act, &[], ""), sent);
    }
    assert_eq!(
        said_after(both_done(RELEASE_WITH_NEXT), &RELEASE_WITH_NEXT.words()),
        [patched(r#"{"next":"Look at the phone"}"#), given_back()]
    );
}

#[test]
fn a_note_and_an_empty_text() {
    assert_eq!(
        said_with(NOTE, &[], ""),
        patched(r#"{"progress":"Half of it"}"#)
    );
    assert_eq!(
        said_after(
            both_done(RELEASE_WITH_NEXT),
            &RELEASE.words_with(&["--next", ""])
        ),
        [patched(r#"{"next":""}"#), given_back()]
    );
}

#[test]
fn a_note_with_every_field() {
    let words = NOTE.words_with(&[
        "--waits",
        "a review",
        "--next",
        "Look at the phone",
        "--branch",
        "engine:feat/move:it",
        "--pr",
        "12",
    ]);

    assert_eq!(
        said_after(both_done(NOTE), &words),
        [
            added_the_branch(r#"{"repository":"engine","name":"feat/move:it","pullRequest":12}"#),
            patched(r#"{"progress":"Half of it","waits":"a review","next":"Look at the phone"}"#),
        ]
    );
}

#[test]
fn a_note_with_one_field() {
    for (values, sent) in [
        (&["--waits", ""], patched(r#"{"waits":""}"#)),
        (
            &["--progress", "The button moved"],
            patched(r#"{"progress":"The button moved"}"#),
        ),
        (
            &["--branch", "engine:feat/move"],
            added_the_branch(r#"{"repository":"engine","name":"feat/move"}"#),
        ),
    ] {
        assert_eq!(said_with(Act { values, ..NOTE }, &[], ""), sent);
    }
}

#[test]
fn a_new_work_with_its_request() {
    const REQUEST_ALONE: [&str; 4] = ["--what", "Move it", "--request", "Move it, please"];
    for act in [START, OPEN] {
        for (parts, sent) in [
            (&[][..], ""),
            (&["--part", "b", "--part", "a"], r#","parts":["b","a"]"#),
        ] {
            let act = Act { values: &[], ..act };

            assert_eq!(
                said_with(act, &[&REQUEST_ALONE, parts].concat(), ""),
                put(&format!(
                    r#"{{"state":"{}","what":"Move it","request":"Move it, please"{sent}}}"#,
                    act.state
                ))
            );
        }
    }
}

#[test]
fn the_commands_on_a_request() {
    for (values, written, sent) in [
        (
            &["--request", "Move it", "--part", "b", "--part", "a"][..],
            r#","request":"Move it","parts":[{"text":"b","done":false},{"text":"a","done":false}]"#,
            r#"{"request":"Move it","parts":["b","a"]}"#,
        ),
        (
            &["--request", "Move it"],
            r#","request":"Move it""#,
            r#"{"request":"Move it"}"#,
        ),
        (
            &["--part", "b"],
            r#","parts":[{"text":"b","done":false}]"#,
            r#"{"parts":["b"]}"#,
        ),
    ] {
        let act = Act {
            values,
            request: written,
            ..REQUEST
        };

        assert_eq!(said_with(act, &[], ""), patched(sent));
    }
    assert_eq!(
        said_with(TICK, &[], ""),
        format!(r#"PATCH {} {{"done":true}}"#, path_of("/parts/2"))
    );
}

#[test]
fn the_largest_number_of_a_part() {
    let session = SessionOnTheRecord::with(vec![UNTICK.done()]);

    session.runs(["untick", NAME, "4294967295"]);

    assert_eq!(
        session.said(),
        [format!(
            r#"PATCH {} {{"done":false}}"#,
            path_of("/parts/4294967295")
        )]
    );
}

#[test]
fn words_of_every_kind() {
    const TEXT: &str = " \"Move\" it \\\n\n\t\u{e9}\u{1f600} ";
    let text = serde_json::to_string(TEXT).unwrap();
    let written = format!(r#","request":{text},"parts":[{{"text":{text},"done":false}}]"#);
    let act = Act {
        request: "",
        ..REQUEST
    };
    let session = SessionOnTheRecord::with(vec![act.done_with(&written)]);

    assert_done(&session.runs(["request", NAME, "--request", TEXT, "--part", TEXT]));

    let requested: Requested = serde_json::from_str(&session.bodies()[0]).unwrap();
    assert_eq!(requested.request, TEXT);
    assert_eq!(requested.parts, [TEXT]);
}

#[test]
fn the_words_of_a_person() {
    const TEXT: &str = " \"Take\" \\\n\n\tover \u{e9}\u{1f600} move-the-button ";
    let said = format!(r#"{{"said":{}}}"#, in_json(TEXT));
    for (options, answered, query) in [
        (&[][..], "", ""),
        (
            &["--organization", "Acme"],
            r#","organization":"Acme""#,
            "?organization=Acme",
        ),
    ] {
        let session = SessionOnTheRecord::with(vec![CLAIM.done_with(answered)]);
        keep(&conversation_of(&session.computer), &[typed(TEXT)]);

        assert_done(&session.runs(CLAIM.words_with(&[&["--said", TEXT], options].concat())));

        assert_eq!(
            session.said(),
            [format!("PUT {}{query} {said}", path_of_the_holder(S))]
        );
    }
}

#[test]
fn a_work_for_a_person() {
    const WITH_SPACES: &str = " Ada \"A\" Park \u{e9} ";
    let what = Act {
        values: &["--what", "Push it"],
        ..OPEN
    };

    assert_eq!(
        said_with(what, &["--for", WITH_SPACES], r#","for":"Ada Park""#),
        put(&format!(
            r#"{{"state":"open","what":"Push it","for":{}}}"#,
            in_json(WITH_SPACES)
        ))
    );
    assert_eq!(
        said_with(
            what,
            &[
                "--for",
                "Ada",
                "--request",
                "Push the branch",
                "--part",
                "Push",
                "--organization",
                "Acme",
            ],
            r#","for":"Ada Park","organization":"Acme""#,
        ),
        format!(
            r#"PUT {}&organization=Acme {{"state":"open","what":"Push it","request":"Push the branch","parts":["Push"],"for":"Ada"}}"#,
            path_of("")
        )
    );
}

#[test]
fn texts_of_every_kind() {
    const TEXT: &str = "\"half\" \\ of\nit\t\u{e9}";
    let session = SessionOnTheRecord::with(vec![NOTE.done()]);

    assert_done(&session.runs(["note", NAME, "--progress", TEXT]));

    let noted: NotedProgress = serde_json::from_str(&session.bodies()[0]).unwrap();
    assert_eq!(noted.progress, TEXT);
}

#[test]
fn what_the_server_learns() {
    let session = SessionOnTheRecord::with(done_each());
    let folder = session.computer.home().join("Users/ada/engine");
    fs::create_dir_all(&folder).unwrap();
    for words in words_of_each_command() {
        assert_done(&start_with("s3cret", session.command(words).current_dir(&folder)).ended());
    }

    let requests = session.seen().requests;

    assert_eq!(requests.len(), REQUESTS_OF_THE_COMMANDS);
    for request in requests {
        let headers: Vec<_> = request
            .headers
            .iter()
            .filter(|(name, _)| name != "host")
            .collect();
        let learned = format!("{} {headers:?} {}", request.line, request.body).replace(S, "S");
        for secret in [
            "/Users/ada",
            "s3cret",
            &output_of("hostname", &[]),
            &process::id().to_string(),
            &output_of("id", &["-un"]),
            OS,
            &output_of("uname", &["-s"]),
        ] {
            assert_ne!(secret, "");
            assert!(!learned.contains(secret), "{secret} is in {learned}");
        }
    }
}
