#![cfg(test)]

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;

use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, EACH_THAT_WRITES, NAME, NOTE, OPEN, RELEASE, START, SessionOnTheRecord,
};
use crate::work::W;

const SECRET: &str = "s3cret";
const BRANCH_THAT_CANNOT_BE_REPEATED: &str = "s3cret:a";

fn no_text() -> OsString {
    OsStr::from_bytes(b"s3cret\xff").to_owned()
}

fn assert_each_sends_nothing(cases: Vec<Vec<OsString>>) {
    let session = SessionOnTheRecord::with(Vec::new());
    for words in cases {
        let ran = session.runs(&words);

        let errors = ran.errors();
        assert_eq!(ran.status, Some(2), "{words:?}: {errors}");
        assert_eq!(ran.output, "", "{words:?}");
        let usage = format!("Usage: hivemind work {}", words[0].to_str().unwrap());
        assert!(errors.contains(&usage), "{words:?}: {errors}");
        assert!(!errors.contains(SECRET), "{words:?}: {errors}");
    }
    assert_eq!(session.seen().connections, 0);
}

fn typed(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

fn typed_with(act: Act, more: &[&str]) -> Vec<OsString> {
    act.words_with(more)
        .into_iter()
        .map(OsString::from)
        .collect()
}

fn typed_without_values(act: Act, more: &[&str]) -> Vec<OsString> {
    typed(&[&[act.word, NAME], more].concat())
}

#[test]
fn each_kind_of_word() {
    let mut cases: Vec<_> = EACH_THAT_WRITES
        .iter()
        .flat_map(|act| {
            [
                typed(&[&[act.word], act.values].concat()),
                typed_with(*act, &["another-name"]),
            ]
        })
        .collect();
    for act in [START, CLAIM, COMPLETE] {
        cases.push(typed_with(act, &["--next", SECRET]));
    }
    for act in [START, OPEN] {
        cases.push(typed_without_values(act, &[]));
        cases.push(typed_without_values(act, &["--what", ""]));
    }
    for values in [
        vec!["--next", SECRET, "--next", SECRET],
        vec!["--next"],
        vec![],
        vec!["--pr", "12"],
        vec!["--branch", "engine:feat/move", "--pr", "0"],
        vec!["--branch", "engine:feat/move", "--pr", "-1"],
        vec!["--branch", "engine:feat/move", "--pr", SECRET],
        vec!["--branch", "engine:feat/move", "--pr", "4294967296"],
        vec!["--branch", SECRET],
        vec!["--branch", ":s3cret"],
        vec!["--branch", "s3cret:"],
    ] {
        cases.push(typed_without_values(NOTE, &values));
    }
    cases.push(typed(&["list", NAME]));
    cases.push(typed(&["list", "--next", SECRET]));
    cases.push([typed_without_values(NOTE, &["--progress"]), vec![no_text()]].concat());

    assert_each_sends_nothing(cases);
}

#[test]
fn the_same_faults_at_the_other_commands() {
    let mut cases = vec![
        typed_with(OPEN, &["--next", SECRET]),
        typed_with(NOTE, &["--what", SECRET]),
        typed_with(RELEASE, &["--what", SECRET]),
        typed_without_values(RELEASE, &["--next", SECRET, "--next", SECRET]),
        typed_without_values(RELEASE, &["--next"]),
        typed_without_values(START, &["--what", "Move", SECRET, "button"]),
    ];
    for act in [START, OPEN] {
        cases.push(typed_without_values(
            act,
            &["--what", SECRET, "--what", SECRET],
        ));
        cases.push(typed_without_values(act, &["--what"]));
    }

    assert_each_sends_nothing(cases);
}

#[test]
fn an_option_that_a_command_does_not_take() {
    let mut cases = vec![typed(&["list", "--color", SECRET])];
    for act in EACH_THAT_WRITES {
        cases.push(typed_with(act, &["--color", SECRET]));
    }
    for option in [
        ["--progress", SECRET],
        ["--waits", SECRET],
        ["--branch", BRANCH_THAT_CANNOT_BE_REPEATED],
        ["--pr", "12"],
    ] {
        cases.push(typed(&[&["list"][..], &option].concat()));
        for act in EACH_THAT_WRITES {
            if act.word != NOTE.word {
                cases.push(typed_with(act, &option));
            }
        }
    }
    cases.push(typed(&["list", "--what", SECRET]));
    for act in [CLAIM, COMPLETE] {
        cases.push(typed_with(act, &["--what", SECRET]));
    }

    assert_each_sends_nothing(cases);
}

#[test]
fn an_option_of_a_note_that_stands_twice_or_without_its_value() {
    let branch = ["--branch", BRANCH_THAT_CANNOT_BE_REPEATED];
    let number = ["--pr", "12"];
    let mut cases = vec![typed_without_values(
        NOTE,
        &[branch, number, number].concat(),
    )];
    for option in [["--progress", SECRET], ["--waits", SECRET], branch] {
        cases.push(typed_without_values(NOTE, &[option, option].concat()));
    }
    for option in ["--progress", "--waits", "--branch"] {
        cases.push(typed_without_values(NOTE, &[option]));
    }
    cases.push(typed_without_values(
        NOTE,
        &[&branch[..], &["--pr"]].concat(),
    ));

    assert_each_sends_nothing(cases);
}

#[test]
fn a_text_that_is_not_utf_8() {
    let mut cases: Vec<_> = EACH_THAT_WRITES
        .iter()
        .map(|act| [typed(&[act.word]), vec![no_text()], typed(act.values)].concat())
        .collect();
    for (act, option) in [
        (START, "--what"),
        (NOTE, "--waits"),
        (NOTE, "--next"),
        (NOTE, "--branch"),
    ] {
        cases.push([typed_without_values(act, &[option]), vec![no_text()]].concat());
    }
    cases.push([typed_with(CLAIM, &["--organisation"]), vec![no_text()]].concat());

    assert_each_sends_nothing(cases);
}

#[test]
fn faults_of_the_two_options_on_the_organisation() {
    let mut cases = vec![
        typed_without_values(NOTE, &["--organisation", SECRET]),
        typed_without_values(NOTE, &["--without-organisation"]),
        typed(&["list", "--organisation", SECRET]),
        typed(&["list", "--without-organisation"]),
        typed(&["complete", W, "--organisation", SECRET]),
    ];
    for act in EACH_THAT_WRITES {
        for options in [
            vec!["--organisation"],
            vec!["--organisation", ""],
            vec!["--organisation", SECRET, "--organisation", SECRET],
            vec!["--without-organisation", "--without-organisation"],
            vec!["--organisation", SECRET, "--without-organisation"],
        ] {
            cases.push(typed_with(act, &options));
        }
    }

    assert_each_sends_nothing(cases);
}
