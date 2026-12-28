#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use crate::computer::Computer;
use crate::quick_watcher::seconds;
use crate::server::{
    ASKED_FOR_A_WORK, Replies, Reply, told_a_pull_request_of, told_as_completed, told_as_failed,
};
use crate::session::{
    P, Session, answered_with, assert_kept_for_later, assert_taken, errors_of_a_refused,
};
use crate::work::{KEY, W};

fn assert_told_after(break_it: impl Fn(&Computer) -> PathBuf, put_it_right: impl Fn(&Computer)) {
    let session = Session::with(vec![Reply::taken(), Reply::without_a_work()]);
    let at_fault = break_it(&session.computer);

    let ran = session.ends_with("complete");

    assert_kept_for_later(&ran);
    assert!(
        ran.errors().contains(at_fault.to_str().unwrap()),
        "{}",
        ran.errors()
    );
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    put_it_right(&session.computer);
    assert_eq!(session.takes_work().status, Some(0));
    assert_eq!(session.said(), [&told_as_completed(W), ASKED_FOR_A_WORK]);
}

#[test]
fn the_record_cannot_be_written() {
    let session = Session::answered(&[204]);
    let folder = session.computer.cannot_write_the_record_of(W);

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
fn the_command_was_killed_before_the_server_answered() {
    let session = Session::with(vec![
        Reply::silence(),
        Reply::taken(),
        Reply::without_a_work(),
    ]);
    let pull_request = told_a_pull_request_of(W, P);
    let command = session.starts(&["link", W, P]);
    assert_eq!(session.server.next_arrival(), pull_request);
    command.killed();

    assert_eq!(session.takes_work().status, Some(0));

    assert_eq!(
        session.said(),
        [&pull_request, &pull_request, ASKED_FOR_A_WORK]
    );
}

fn is_killed_while_it_writes_its_step(session: &Session) -> bool {
    let unfinished = session.computer.record_file(W).with_extension("json.new");
    let mut command = session.starts(&["complete", W]);
    while !unfinished.exists() && command.still_runs() {}
    command.killed();
    unfinished.exists()
}

#[test]
fn the_command_was_killed_while_it_wrote_its_step() {
    let session = Session::answered(&[500, 204, 204]);
    assert_kept_for_later(&session.links(P));
    let record = session.computer.record_file(W);
    let before = fs::read_to_string(&record)
        .unwrap()
        .replace("Move the button to the left", &"Move it ".repeat(100_000));
    let (usable, unusable) = (r#""take""#, r#""takes""#);
    session.computer.replace_in_the_settings(usable, unusable);
    let was_killed_in_time = (0..50).any(|_| {
        fs::write(&record, &before).unwrap();
        is_killed_while_it_writes_its_step(&session)
    });
    assert!(was_killed_in_time);
    assert_eq!(fs::read_to_string(&record).unwrap(), before);
    session.computer.replace_in_the_settings(unusable, usable);

    assert_taken(&session.ends_with("complete"));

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
    let command = session.starts(&["complete", W]);
    assert_eq!(session.server.next_arrival(), pull_request);
    let folder = session.computer.cannot_write_the_record_of(W);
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
fn a_step_waits_while_the_taking_is_off() {
    let session =
        Session::with([answered_with(&[500, 204]), vec![Reply::without_a_work()]].concat());
    let step = told_as_completed(W);
    session
        .computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    assert_kept_for_later(&session.ends_with("complete"));
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [step.as_str()]
    );

    assert_eq!(session.takes_work().status, Some(1));

    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    session
        .computer
        .replace_in_the_settings(r#""take":false"#, r#""take":true"#);
    assert_eq!(session.takes_work().status, Some(0));
    assert_eq!(session.said(), [&step, &step, ASKED_FOR_A_WORK]);
}

#[test]
fn a_step_waits_at_a_watcher_while_the_taking_is_off() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: answered_with(&[500, 204]),
    });
    session
        .computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    let _watcher = session.is_watched();
    assert_kept_for_later(&session.ends_with("complete"));
    let step = told_as_completed(W);
    session.server.arrivals_until(&step, seconds(10));

    session.server.arrivals_until(&step, seconds(75));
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
