#![cfg(test)]

use std::fs;
use std::process::Stdio;

use nix::pty::openpty;

use crate::computer::PROGRAM;
use crate::processes::output_before_the_longest_wait;
use crate::runs::{ran_with, shell_on, work_command_on};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, told_a_pull_request_of, told_as_completed, told_as_failed,
};
use crate::session::{ANOTHER_ADDRESS, P, Session, assert_taken};
use crate::work::W;

#[test]
fn a_pull_request_and_the_end() {
    let session = Session::answered(&[204, 204]);
    for (command, step) in [
        (format!("link {W} {P}"), told_a_pull_request_of(W, P)),
        (format!("complete {W}"), told_as_completed(W)),
    ] {
        let ran = ran_with(&mut shell_on(
            &session.computer,
            &format!("exec '{PROGRAM}' work {command} <&-"),
        ));

        assert_taken(&ran);
        assert_eq!(session.server.next_arrival(), step);
    }
}

#[test]
fn a_work_that_was_not_done() {
    let session = Session::answered(&[204]);
    let terminal = openpty(None, None).unwrap();
    let started = work_command_on(&session.computer, &["fail", W])
        .stdin(terminal.slave)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let output = output_before_the_longest_wait(started);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(session.said(), [told_as_failed(W)]);
}

#[test]
fn an_end_without_a_pull_request() {
    let session = Session::answered(&[204]);

    assert_taken(&session.ends_with("complete"));

    assert_eq!(session.said(), [told_as_completed(W)]);
}

#[test]
fn two_pull_requests() {
    let session = Session::answered(&[204, 204]);

    assert_taken(&session.links(P));
    assert_taken(&session.links(ANOTHER_ADDRESS));

    assert_eq!(
        session.said(),
        [
            told_a_pull_request_of(W, P),
            told_a_pull_request_of(W, ANOTHER_ADDRESS)
        ]
    );
}

#[test]
fn a_word_too_many_and_a_word_too_few() {
    let session = Session::with(vec![Reply::without_a_work()]);
    let record = session.computer.record_file(W);
    let before = fs::read(&record).unwrap();
    for (words, taken) in [
        (vec!["complete", W, P], "complete <identifier>"),
        (
            vec!["fail", W, "no login at /Users/ada"],
            "fail <identifier>",
        ),
        (vec!["link", W, P, P], "link <identifier> <address>"),
        (vec!["link", W], "link <identifier> <address>"),
        (vec!["complete"], "complete <identifier>"),
        (vec!["fail"], "fail <identifier>"),
        (vec!["link"], "link <identifier> <address>"),
    ] {
        let ran = session.runs(&words);

        let errors = ran.errors();
        assert_eq!(ran.status, Some(2), "{errors}");
        assert!(
            errors.contains(&format!("hivemind work {taken}")),
            "{errors}"
        );
        for given in [W, P, "/Users/ada"] {
            assert!(!errors.contains(given), "{errors}");
        }
    }
    assert_eq!(fs::read(&record).unwrap(), before);

    assert_eq!(session.takes_work().status, Some(0));

    assert_eq!(session.said(), [ASKED_FOR_A_WORK]);
}
