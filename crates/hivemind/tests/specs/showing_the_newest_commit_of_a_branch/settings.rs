#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use super::{C, assert_prints, computer_that_reaches, shown_on, with_the_commit};
use crate::computer::Computer;
use crate::session_on_the_record::{assert_holds_each, line_of_a_failure};

fn assert_sends_nothing_after(spoil: impl Fn(&Computer) -> PathBuf) {
    let (computer, server) = computer_that_reaches(Vec::new());
    let file_at_fault = spoil(&computer);

    assert_holds_each(
        &line_of_a_failure(&shown_on(&computer)),
        &["Nothing was sent", file_at_fault.to_str().unwrap()],
    );

    assert_eq!(server.seen().connections, 0);
}

fn assert_prints_the_commit_after(change: impl Fn(&Computer)) {
    let (computer, _server) = computer_that_reaches(vec![with_the_commit(C)]);
    change(&computer);

    assert_prints(C, &shown_on(&computer));
}

#[test]
fn something_is_missing_on_the_computer() {
    assert_sends_nothing_after(|computer| {
        fs::remove_file(computer.settings_file()).unwrap();
        computer.settings_file()
    });
    assert_sends_nothing_after(|computer| {
        fs::remove_file(computer.key_file()).unwrap();
        computer.key_file()
    });
}

#[test]
fn settings_that_cannot_be_used() {
    assert_sends_nothing_after(|computer| {
        computer.replace_in_the_settings(r#""take":true"#, r#""take":true,"color":"red""#);
        computer.settings_file()
    });
}

#[test]
fn the_taking_is_off() {
    assert_prints_the_commit_after(Computer::takes_no_work);
    assert_prints_the_commit_after(|computer| {
        computer.replace_in_the_settings(r#""take":true,"#, "");
    });
}

#[test]
fn the_folder_for_sessions_is_removed() {
    assert_prints_the_commit_after(|computer| {
        let folder = computer.home().join("projects");
        fs::create_dir(&folder).unwrap();
        computer.replace_in_the_settings(
            "/nowhere\",\"take",
            &format!("{}\",\"take", folder.display()),
        );
        fs::remove_dir(folder).unwrap();
    });
}
