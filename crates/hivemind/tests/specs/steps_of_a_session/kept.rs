#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use crate::computer::Computer;
use crate::runs::{start, work_command_on};
use crate::server::{Reply, told_a_pull_request_of, told_as_completed, told_as_failed};
use crate::session::{
    P, Session, answered_with, assert_kept_for_later, assert_taken, errors_of_a_refused,
};
use crate::work::{KEY, W};

fn put_a_folder_where_the_record_is_written(computer: &Computer) -> PathBuf {
    let folder = computer.record_file(W).with_extension("json.new");
    fs::create_dir(&folder).unwrap();
    folder
}

fn assert_told_after(break_it: impl Fn(&Computer) -> PathBuf, put_it_right: impl Fn(&Computer)) {
    let session = Session::answered(&[204]);
    let at_fault = break_it(&session.computer);

    let ran = session.ends_with("complete");

    assert_kept_for_later(&ran);
    assert!(
        ran.errors().contains(at_fault.to_str().unwrap()),
        "{}",
        ran.errors()
    );
    put_it_right(&session.computer);
    assert_taken(&session.ends_with("complete"));
    assert_eq!(session.said(), [told_as_completed(W)]);
}

#[test]
fn the_record_cannot_be_written() {
    let session = Session::answered(&[204]);
    let folder = put_a_folder_where_the_record_is_written(&session.computer);

    let errors = errors_of_a_refused(&session.ends_with("complete"));

    let file = session.computer.record_file(W);
    assert!(errors.contains(file.to_str().unwrap()), "{errors}");
    assert!(errors.contains("was not kept"), "{errors}");
    assert!(!errors.contains("is kept"), "{errors}");
    fs::remove_dir(folder).unwrap();
    assert_taken(&session.ends_with("fail"));
    assert_eq!(session.said(), [told_as_failed(W)]);
}

#[test]
fn a_record_is_written_beside_the_one_before_it() {
    let session = Session::answered(&[204]);
    let record = session.computer.record_file(W);
    let before = fs::read(&record).unwrap();
    let same_file = session.computer.home().join("same-file");
    fs::hard_link(&record, &same_file).unwrap();

    assert_taken(&session.ends_with("complete"));

    assert_eq!(fs::read(same_file).unwrap(), before);
    assert_ne!(fs::read(record).unwrap(), before);
}

#[test]
fn the_command_was_killed_while_it_wrote_its_step() {
    let session = Session::answered(&[500, 204, 204]);
    assert_kept_for_later(&session.links(P));
    let record = session.computer.record_file(W);
    let whole = fs::read(&record).unwrap();
    let unfinished = record.with_extension("json.new");
    fs::write(&unfinished, &whole[..whole.len() / 2]).unwrap();

    assert_taken(&session.ends_with("complete"));

    assert!(!unfinished.exists());
    let pull_request = told_a_pull_request_of(W, P);
    assert_eq!(
        session.said(),
        [pull_request.clone(), pull_request, told_as_completed(W)]
    );
}

#[test]
fn the_answer_cannot_be_written_down() {
    let around = tempfile::tempdir().unwrap();
    let answers = around.path().join("answers");
    let pull_request = told_a_pull_request_of(W, P);
    let session = Session::with(
        [
            answered_with(&[500]),
            vec![Reply::taken_once_there_is(answers.clone())],
            answered_with(&[204, 204]),
        ]
        .concat(),
    );
    assert_kept_for_later(&session.links(P));
    assert_eq!(session.server.next_arrival(), pull_request);
    let command = start(&mut work_command_on(&session.computer, &["complete", W]));
    assert_eq!(session.server.next_arrival(), pull_request);
    let folder = put_a_folder_where_the_record_is_written(&session.computer);
    fs::write(answers, "").unwrap();

    let ran = command.ended();

    assert_kept_for_later(&ran);
    let file = session.computer.record_file(W);
    assert!(
        ran.errors().contains(file.to_str().unwrap()),
        "{}",
        ran.errors()
    );
    fs::remove_dir(folder).unwrap();
    assert_taken(&session.ends_with("complete"));
    assert_eq!(
        session.said(),
        [
            pull_request.clone(),
            pull_request.clone(),
            pull_request,
            told_as_completed(W)
        ]
    );
}

#[test]
fn a_computer_without_settings_keeps_the_step() {
    let aside = |computer: &Computer| computer.folder().join("aside");
    assert_told_after(
        |computer| {
            fs::rename(computer.settings_file(), aside(computer)).unwrap();
            computer.settings_file()
        },
        |computer| fs::rename(aside(computer), computer.settings_file()).unwrap(),
    );
}

#[test]
fn a_computer_whose_settings_hold_an_unknown_key_keeps_the_step() {
    assert_told_after(
        |computer| {
            computer.replace_in_the_settings(r#""take""#, r#""takes""#);
            computer.settings_file()
        },
        |computer| computer.replace_in_the_settings(r#""takes""#, r#""take""#),
    );
}

#[test]
fn a_computer_without_a_key_keeps_the_step() {
    assert_told_after(
        |computer| {
            fs::remove_file(computer.key_file()).unwrap();
            computer.key_file()
        },
        |computer| assert!(computer.set_key(KEY.as_bytes()).status.success()),
    );
}

#[test]
fn the_taking_was_turned_off() {
    let without_the_folder = |session: &Session| {
        fs::remove_dir_all(session.agent.folder()).unwrap();
    };
    let without_the_taking = |session: &Session| {
        session
            .computer
            .replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    };
    let without_a_word_on_the_taking = |session: &Session| {
        session
            .computer
            .replace_in_the_settings(r#""take":true,"#, "");
    };
    let changes: [&dyn Fn(&Session); 3] = [
        &without_the_folder,
        &without_the_taking,
        &without_a_word_on_the_taking,
    ];
    for change in changes {
        let session = Session::answered(&[204]);
        change(&session);

        assert_taken(&session.links(P));

        assert_eq!(session.said(), [told_a_pull_request_of(W, P)]);
    }
}
