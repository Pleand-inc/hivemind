#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use crate::computer::Computer;
use crate::session_on_the_record::{
    REQUESTS_OF_THE_COMMANDS, SessionOnTheRecord, assert_done, assert_holds_each, done_each,
    line_of_a_failure, words_of_each_command,
};

fn assert_each_sends_nothing_after(spoil: impl Fn(&Computer) -> PathBuf) {
    let session = SessionOnTheRecord::with(Vec::new());
    let file_at_fault = spoil(&session.computer);
    for words in words_of_each_command() {
        let line = line_of_a_failure(&session.runs(words));

        assert_holds_each(
            &line,
            &["Nothing was sent", file_at_fault.to_str().unwrap()],
        );
    }
    assert_eq!(session.seen().connections, 0);
}

fn assert_each_works_after(change: impl Fn(&Computer)) {
    let session = SessionOnTheRecord::with(done_each());
    change(&session.computer);
    for words in words_of_each_command() {
        assert_done(&session.runs(words));
    }
    assert_eq!(session.seen().requests.len(), REQUESTS_OF_THE_COMMANDS);
}

#[test]
fn something_is_missing() {
    assert_each_sends_nothing_after(|computer| {
        fs::remove_file(computer.settings_file()).unwrap();
        computer.settings_file()
    });
    assert_each_sends_nothing_after(|computer| {
        computer.replace_in_the_settings(r#""take":true"#, r#""take":true,"color":"red""#);
        computer.settings_file()
    });
    assert_each_sends_nothing_after(|computer| {
        fs::remove_file(computer.key_file()).unwrap();
        computer.key_file()
    });
}

#[test]
fn the_taking_is_off() {
    assert_each_works_after(|computer| {
        computer.replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    });
    assert_each_works_after(|computer| computer.replace_in_the_settings(r#""take":true,"#, ""));
}

#[test]
fn the_folder_for_sessions_is_removed() {
    assert_each_works_after(|computer| {
        let folder = computer.home().join("projects");
        fs::create_dir(&folder).unwrap();
        computer.replace_in_the_settings(
            "/nowhere\",\"take",
            &format!("{}\",\"take", folder.display()),
        );
        fs::remove_dir(folder).unwrap();
    });
}
