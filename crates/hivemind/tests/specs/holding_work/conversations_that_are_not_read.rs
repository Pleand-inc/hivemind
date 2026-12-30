#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use crate::computer::{Computer, give};
use crate::conversation::{
    ASKED, WORDS, claim_for, claim_that_was_sent_with, conversation_of, keep, projects_of, typed,
};
use crate::session_on_the_record::{
    CLAIM, S, SessionOnTheRecord, assert_done, assert_holds_each, line_of_a_failure,
};

const NOT_ALLOWED: &str = "Permission denied";

fn assert_sends_nothing_after(spoil: impl Fn(&Computer), told: &[&str]) {
    let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
    spoil(&session.computer);
    let projects = projects_of(&session.computer);

    let line = line_of_a_failure(&session.runs(claim_for(WORDS)));

    assert_holds_each(&line, &["Nothing was sent", projects.to_str().unwrap()]);
    assert_holds_each(&line, told);
    assert_eq!(session.seen().connections, 0);
}

#[test]
fn no_conversation() {
    const TOLD: [&str; 2] = [
        "No conversation of this session was found",
        "nobody can tell what a person wrote in it",
    ];
    assert_sends_nothing_after(
        |computer| fs::remove_file(conversation_of(computer)).unwrap(),
        &TOLD,
    );
    assert_sends_nothing_after(
        |computer| fs::remove_dir_all(computer.home().join(".claude")).unwrap(),
        &TOLD,
    );
}

#[test]
fn a_fault_of_the_settings_before_one_of_the_conversation() {
    let session = SessionOnTheRecord::with(Vec::new());
    let settings = session.computer.settings_file();
    fs::remove_file(&settings).unwrap();
    fs::remove_file(conversation_of(&session.computer)).unwrap();

    let line = line_of_a_failure(&session.runs(claim_for(WORDS)));

    assert_holds_each(&line, &["Nothing was sent", settings.to_str().unwrap()]);
}

fn assert_names_what_may_not_be_read(path_in: impl Fn(&Computer) -> PathBuf) {
    let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
    let path = path_in(&session.computer);
    give(&path, 0o000);

    let line = line_of_a_failure(&session.runs(claim_for(WORDS)));

    give(&path, 0o700);
    assert_holds_each(
        &line,
        &[
            "Nothing was sent",
            &format!("{}: {NOT_ALLOWED}", path.display()),
        ],
    );
    assert_eq!(session.seen().connections, 0);
}

#[test]
fn a_conversation_that_may_not_be_read() {
    assert_names_what_may_not_be_read(conversation_of);
    assert_names_what_may_not_be_read(projects_of);
}

#[test]
fn one_of_two_files_may_not_be_read() {
    for (unread, read) in [("-srv-a", "-srv-b"), ("-srv-b", "-srv-a")] {
        for (text, is_sent) in [(ASKED, true), ("Go on", false)] {
            let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
            fs::remove_file(conversation_of(&session.computer)).unwrap();
            let [unread, read] = [unread, read].map(|folder| {
                projects_of(&session.computer)
                    .join(folder)
                    .join(format!("{S}.jsonl"))
            });
            keep(&unread, &[typed(ASKED)]);
            give(&unread, 0o000);
            keep(&read, &[typed(text)]);

            let ran = session.runs(claim_for(WORDS));

            if is_sent {
                assert_done(&ran);
                assert_eq!(session.said(), [claim_that_was_sent_with(WORDS)]);
            } else {
                let line = line_of_a_failure(&ran);
                assert_holds_each(&line, &["Nothing was sent", unread.to_str().unwrap()]);
                assert_eq!(session.seen().connections, 0);
            }
        }
    }
}
