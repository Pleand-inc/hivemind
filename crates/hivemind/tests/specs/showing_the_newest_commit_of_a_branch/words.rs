#![cfg(test)]

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

use super::{computer_that_reaches, showing};
use crate::runs::ran_with;

const USAGE: &str = "Usage: hivemind branch show <owner>/<repository> <branch>";
const REPOSITORIES_THAT_DO_NOT_FIT: [&str; 12] = [
    "engine",
    "ada/",
    "/engine",
    "ada/engine/x",
    "../engine",
    "./engine",
    "ada/..",
    "ada/.",
    "ada/en gine",
    "a%da/engine",
    "ädä/engine",
    "https://code.example/ada/engine",
];
const NO_TEXT: &[u8] = b"s3cret\xff";

fn assert_refused(words: &[&OsStr]) {
    let (computer, server) = computer_that_reaches(Vec::new());

    let ran = ran_with(&mut showing(&computer, words));

    let errors = ran.errors();
    assert_eq!(ran.status, Some(2), "{words:?}: {errors}");
    assert_eq!(ran.output, "", "{words:?}");
    assert!(errors.contains(USAGE), "{words:?}: {errors}");
    let told = errors.replace(USAGE, "");
    for word in words {
        let word = word.to_string_lossy();
        let is_told = word.len() > 2 && told.contains(word.trim_end_matches('\u{fffd}'));
        assert!(!is_told, "{word:?}: {errors}");
    }
    assert_eq!(server.seen().connections, 0, "{words:?}");
}

#[test]
fn repositories_that_do_not_fit() {
    for repository in REPOSITORIES_THAT_DO_NOT_FIT {
        assert_refused(&[repository, "develop"].map(OsStr::new));
    }
    assert_refused(&[OsStr::from_bytes(NO_TEXT), OsStr::new("develop")]);
}

#[test]
fn branches_that_do_not_fit() {
    for branch in ["", ".", ".."] {
        assert_refused(&["ada/engine", branch].map(OsStr::new));
    }
    assert_refused(&[OsStr::new("ada/engine"), OsStr::from_bytes(NO_TEXT)]);
}

#[test]
fn a_word_that_is_missing_and_one_too_many() {
    assert_refused(&["ada/engine"].map(OsStr::new));
    assert_refused(&["ada/engine", "develop", "s3cret"].map(OsStr::new));
}
