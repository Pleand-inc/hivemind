#![cfg(test)]

use std::env::consts::OS;
use std::fs;
use std::process::{self, Command};

use serde::Deserialize;

use crate::runs::start_with;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, EACH_THAT_WRITES, NAME, NOTE, OPEN, RELEASE, S, START,
    SessionOnTheRecord, assert_done, done_each, words_of_each_command,
};

#[derive(Deserialize)]
struct NotedProgress {
    progress: String,
}

fn said_with(act: Act, more: &[&str], answered: &str) -> String {
    let session = SessionOnTheRecord::with(vec![act.done_with(answered)]);
    assert_done(&session.runs(act.words_with(more)));
    session.said().concat()
}

fn output_of(program: &str, arguments: &[&str]) -> String {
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

    assert_eq!(requests.len(), EACH_THAT_WRITES.len() + 1);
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
