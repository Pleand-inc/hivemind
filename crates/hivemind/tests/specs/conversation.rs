#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

use crate::computer::Computer;
use crate::session_on_the_record::{
    CLAIM, NAME, S, SessionOnTheRecord, assert_done, assert_holds_each, body_with,
    line_of_a_failure,
};

pub const WORDS: &str = "take over move-the-button";
pub const ASKED: &str = "Please take over move-the-button from the other one";
pub const FOLDER: &str = "-srv-projects";
pub const NOT_FOUND: &str = "No message that a person wrote in this session holds the words";

pub fn in_json(text: &str) -> String {
    serde_json::to_string(text).unwrap()
}

pub fn typed_with(content: &str, beside: &str) -> String {
    format!(
        r#"{{"type":"user","origin":{{"kind":"human"}},"message":{{"content":{content}}}{beside}}}"#
    )
}

pub fn typed(text: &str) -> String {
    typed_with(&in_json(text), "")
}

pub fn sent_while_the_session_worked(prompt: &str) -> String {
    format!(
        r#"{{"type":"attachment","attachment":{{"type":"queued_command","origin":{{"kind":"human"}},"prompt":{prompt}}}}}"#
    )
}

pub fn projects_of(computer: &Computer) -> PathBuf {
    computer.home().join(".claude/projects")
}

pub fn conversation_of(computer: &Computer) -> PathBuf {
    projects_of(computer)
        .join(FOLDER)
        .join(format!("{S}.jsonl"))
}

pub fn keep(file: &Path, lines: &[String]) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, lines.join("\n") + "\n").unwrap();
}

pub fn session_that_was_told(lines: &[String]) -> SessionOnTheRecord {
    let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
    keep(&conversation_of(&session.computer), lines);
    session
}

pub fn claim_for(words: &str) -> Vec<String> {
    CLAIM.words_with(&["--said", words])
}

pub fn claim_that_was_sent_with(words: &str) -> String {
    let said = body_with(&format!(r#""said":{}"#, in_json(words)));
    format!("POST /works/{NAME}/claim {said}")
}

pub fn assert_sends(session: SessionOnTheRecord, words: &str) {
    assert_done(&session.runs(claim_for(words)));

    assert_eq!(session.said(), [claim_that_was_sent_with(words)]);
}

pub fn assert_finds_nothing(session: SessionOnTheRecord, words: &str) {
    let line = line_of_a_failure(&session.runs(claim_for(words)));

    assert_holds_each(&line, &["Nothing was sent", NOT_FOUND]);
    assert_eq!(session.seen().connections, 0);
}
