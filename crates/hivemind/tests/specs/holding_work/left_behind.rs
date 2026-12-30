#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

use crate::processes::processes_with_the_file;
use crate::runs::{Ran, copy_of_hivemind_in, in_the_environment_of_a_test, ran_with};
use crate::server::Reply;
use crate::session_on_the_record::{
    COMMANDS, S, SessionOnTheRecord, VARIABLE_OF_THE_SESSION, assert_done, done_each,
    line_of_a_failure, refused_with, words_of_each_command,
};
use crate::work::KEY;

pub fn files_in(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files.insert(path.clone(), Vec::new());
                folders.push(path);
            } else {
                files.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    files
}

fn each_refused() -> SessionOnTheRecord {
    SessionOnTheRecord::with(vec![refused_with("done", ""); COMMANDS])
}

fn assert_failed(ran: &Ran) {
    line_of_a_failure(ran);
}

fn assert_leaves_nothing(session: &SessionOnTheRecord, check: impl Fn(&Ran)) {
    let folder_that_no_test_reads = TempDir::new().unwrap();
    let hivemind = copy_of_hivemind_in(folder_that_no_test_reads.path());
    let around = TempDir::new().unwrap();
    let [folder, temporary] = ["folder", "temporary"].map(|name| around.path().join(name));
    for folder in [&folder, &temporary] {
        fs::create_dir(folder).unwrap();
        fs::write(folder.join("file"), "before").unwrap();
    }
    let files = || [files_in(session.computer.home()), files_in(around.path())];
    let before = files();

    for words in words_of_each_command() {
        let mut command = Command::new(&hivemind);
        command.arg("work").args(&words).current_dir(&folder);
        let mut command = in_the_environment_of_a_test(&session.computer, command);
        command
            .env(VARIABLE_OF_THE_SESSION, S)
            .env("TMPDIR", &temporary);

        check(&ran_with(&mut command));

        assert_eq!(processes_with_the_file(&hivemind), [""; 0], "{words:?}");
        assert!(files() == before, "{words:?}");
    }
}

#[test]
fn what_a_command_leaves_behind() {
    assert_leaves_nothing(&SessionOnTheRecord::with(done_each()), assert_done);
    assert_leaves_nothing(&each_refused(), assert_failed);
    assert_leaves_nothing(&SessionOnTheRecord::that_reaches_no_server(), assert_failed);
}

#[test]
fn the_key_in_each_way_in_which_a_command_ends() {
    for session in [
        SessionOnTheRecord::with(done_each()),
        each_refused(),
        SessionOnTheRecord::with(vec![Reply::of(401, KEY); COMMANDS]),
        SessionOnTheRecord::that_reaches_no_server(),
    ] {
        for words in words_of_each_command() {
            let ran = session.runs(&words);

            assert!(!ran.output.contains(KEY), "{words:?}: {}", ran.output);
            assert!(!ran.errors().contains(KEY), "{words:?}: {}", ran.errors());
        }
    }
}
