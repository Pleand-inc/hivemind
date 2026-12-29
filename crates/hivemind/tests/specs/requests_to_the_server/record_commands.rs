#![cfg(test)]

use std::env::consts::OS;
use std::fs;
use std::process::{self, Command};

use serde::Deserialize;

use crate::conversation::{conversation_of, in_json, keep, typed};
use crate::runs::start_with;
use crate::session_on_the_record::{
    Act, CLAIM, COMMANDS, COMPLETE, NAME, NOTE, OPEN, RELEASE, REQUEST, S, START,
    SessionOnTheRecord, TICK, UNTICK, assert_done, body_with, done_each, words_of_each_command,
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

pub fn output_of(program: &str, arguments: &[&str]) -> String {
    let output = Command::new(program).args(arguments).output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn each_command() {
    const WHAT: &str = r#","what":"Move the button to the left""#;
    for (act, more, beside) in [
        (START, &[][..], WHAT),
        (OPEN, &[], WHAT),
        (CLAIM, &[], ""),
        (RELEASE, &[], ""),
        (
            RELEASE,
            &["--next", "Look at the phone"],
            r#","next":"Look at the phone""#,
        ),
        (COMPLETE, &[], ""),
    ] {
        assert_eq!(
            said_with(act, more, ""),
            format!(
                r#"POST /works/{NAME}/{} {{"session":"{S}"{beside}}}"#,
                act.word
            )
        );
    }
}

#[test]
fn a_note_and_an_empty_text() {
    assert_eq!(
        said_with(NOTE, &[], ""),
        format!(r#"POST /works/{NAME}/note {{"session":"{S}","progress":"Half of it"}}"#)
    );
    assert_eq!(
        said_with(RELEASE, &["--next", ""], ""),
        format!(r#"POST /works/{NAME}/release {{"session":"{S}","next":""}}"#)
    );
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
                format!(
                    "POST /works/{NAME}/{} {}",
                    act.word,
                    body_with(&format!(
                        r#""what":"Move it","request":"Move it, please"{sent}"#
                    ))
                )
            );
        }
    }
}

#[test]
fn the_commands_on_a_request() {
    for (act, values, written, sent) in [
        (
            REQUEST,
            &["--request", "Move it", "--part", "b", "--part", "a"][..],
            r#","request":"Move it","parts":[{"text":"b","done":false},{"text":"a","done":false}]"#,
            r#""request":"Move it","parts":["b","a"]"#,
        ),
        (
            REQUEST,
            &["--request", "Move it"],
            r#","request":"Move it""#,
            r#""request":"Move it""#,
        ),
        (
            REQUEST,
            &["--part", "b"],
            r#","parts":[{"text":"b","done":false}]"#,
            r#""parts":["b"]"#,
        ),
        (TICK, &["2"], TICK.request, r#""part":2"#),
    ] {
        let act = Act {
            values,
            request: written,
            ..act
        };

        assert_eq!(
            said_with(act, &[], ""),
            format!("POST /works/{NAME}/{} {}", act.word, body_with(sent))
        );
    }
}

#[test]
fn the_largest_number_of_a_part() {
    let session = SessionOnTheRecord::with(vec![UNTICK.done()]);

    session.runs(["untick", NAME, "4294967295"]);

    assert_eq!(session.bodies(), [body_with(r#""part":4294967295"#)]);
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
    let said = format!(r#""said":{}"#, in_json(TEXT));
    for (options, organisation) in [
        (&[][..], ""),
        (&["--organisation", "Acme"], r#","organisation":"Acme""#),
    ] {
        let session = SessionOnTheRecord::with(vec![CLAIM.done_with(organisation)]);
        keep(&conversation_of(&session.computer), &[typed(TEXT)]);

        assert_done(&session.runs(CLAIM.words_with(&[&["--said", TEXT], options].concat())));

        assert_eq!(
            session.said(),
            [format!(
                "POST /works/{NAME}/claim {}",
                body_with(&format!("{said}{organisation}"))
            )]
        );
    }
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

    assert_eq!(requests.len(), COMMANDS);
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
