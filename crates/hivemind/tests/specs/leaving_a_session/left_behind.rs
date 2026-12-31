#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::thread;

use tempfile::TempDir;

use super::{
    THE_PERSON_LEFT, assert_ends_without_a_word, ended_for, left_with, told_the_leaving_of,
};
use crate::agent::TestAgent;
use crate::bridges::{OTHER, opened_through_a_bridge};
use crate::companions::{Accompanied, OpenSession, hook_of, hook_on};
use crate::holding_work::left_behind::files_in;
use crate::hook_of_claude_code::assert_done;
use crate::processes::processes_with_the_file;
use crate::quick_watcher::{said_in, seconds};
use crate::runs::{Ran, copy_of_hivemind_in, ran_with};
use crate::server::{ASKED_FOR_A_WORK, Reply};
use crate::session::Session;
use crate::session_on_the_record::{S, address_at_which_nothing_listens, command_in_the_session};
use crate::work::W;

const CLEARED: &str = r#""clear""#;

fn session_answered(replies: Vec<Reply>) -> Session {
    Session::of_a_server_that_goes_on_after(replies, TestAgent::that_starts_a_session())
}

fn files_of_an_end_for(
    reason: &str,
    session: &Session,
    has_a_companion: bool,
) -> (Ran, Vec<PathBuf>) {
    let computer = &session.computer;
    let around = TempDir::new().unwrap();
    let hivemind = copy_of_hivemind_in(around.path());
    let temporary = TempDir::new().unwrap();
    fs::write(temporary.path().join("file"), "before").unwrap();
    let open = if reason == OTHER {
        opened_through_a_bridge()
    } else {
        OpenSession::new()
    };
    let hook = || -> Command {
        let mut hook = hook_of(&hivemind, computer, &open.process);
        hook.env("TMPDIR", temporary.path());
        hook
    };
    if has_a_companion {
        assert_done(&ran_with(&mut hook()));
        computer.waits_for_the_end_of_the_round();
    }
    let processes = processes_with_the_file(&hivemind);
    let files = || {
        let mut files = files_in(computer.home());
        files.extend(files_in(temporary.path()));
        files
    };
    let before = files();
    assert_eq!(processes.len(), usize::from(has_a_companion));
    session.server.arrivals_since_the_last_look();

    let hook = ended_for(reason, &mut hook());

    assert_eq!(processes_with_the_file(&hivemind), processes);
    let mut after = files();
    for (path, bytes) in before {
        assert_eq!(after.remove(&path), Some(bytes), "{}", path.display());
    }
    (hook, after.into_keys().collect())
}

fn assert_that_an_end_leaves_nothing(session: &Session, has_a_companion: bool, status: i32) {
    let (hook, files) = files_of_an_end_for(THE_PERSON_LEFT, session, has_a_companion);

    assert_eq!(hook.status, Some(status), "{}", hook.errors());
    assert_eq!(files, [""; 0].map(PathBuf::from));
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [told_the_leaving_of(S)]
    );
}

#[test]
fn what_an_end_leaves() {
    for (reply, status) in [(Reply::taken(), 0), (Reply::of(500, ""), 1)] {
        let without_a_companion = session_answered(vec![reply.clone()]);
        assert_that_an_end_leaves_nothing(&without_a_companion, false, status);
        let with_one = session_answered(vec![Reply::without_a_work(), reply]);
        assert_that_an_end_leaves_nothing(&with_one, true, status);
    }
}

#[test]
fn an_end_by_clear() {
    for has_a_companion in [false, true] {
        let session = session_answered(vec![Reply::without_a_work()]);

        let (hook, files) = files_of_an_end_for(CLEARED, &session, has_a_companion);

        assert_ends_without_a_word(&hook);
        let folder = session.computer.folder().join("cleared");
        let [the_folder, note] = &files[..] else {
            panic!("{files:?}")
        };
        assert_eq!(the_folder, &folder);
        assert_eq!(note.parent(), Some(&*folder));
        assert!(note.to_str().unwrap().ends_with(S), "{files:?}");
        assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    }
}

#[test]
fn an_end_through_a_bridge() {
    for has_a_companion in [false, true] {
        let session = session_answered(vec![Reply::without_a_work()]);

        let (hook, files) = files_of_an_end_for(OTHER, &session, has_a_companion);

        assert_ends_without_a_word(&hook);
        let folder = session.computer.folder().join("ended");
        let [the_folder, note] = &files[..] else {
            panic!("{files:?}")
        };
        assert_eq!(the_folder, &folder);
        assert_eq!(note.parent(), Some(&*folder));
        assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    }
}

#[test]
fn an_end_that_is_no_leaving() {
    for (reason, is_the_session_of_a_work) in [(CLEARED, false), (THE_PERSON_LEFT, true)] {
        let session = Session::that_waits_for_a_work();
        if is_the_session_of_a_work {
            session.computer.holds_the_id_of_a_session_of(W, S);
        }
        let hivemind = copy_of_hivemind_in(session.computer.home());
        let open = OpenSession::new();

        let hook = ended_for(
            reason,
            &mut hook_of(&hivemind, &session.computer, &open.process),
        );

        assert_ends_without_a_word(&hook);
        assert_eq!(processes_with_the_file(&hivemind), [""; 0], "{reason}");
    }
}

fn leavings_that_arrive_when(nothing_listens: bool, replies: Vec<Reply>) -> usize {
    let session = session_answered(replies);
    let computer = &session.computer;
    let accompanied = Accompanied::quickly_on(computer);
    session.next_question();
    computer.waits_for_the_end_of_the_round();
    let address = session.server.address();
    let elsewhere = address_at_which_nothing_listens();
    if nothing_listens {
        computer.replace_in_the_settings(&address, &elsewhere);
    }
    let mut hook = hook_on(computer, &accompanied.session.process);

    assert_eq!(left_with(&mut hook).status, Some(1));

    if nothing_listens {
        computer.replace_in_the_settings(&elsewhere, &address);
    }
    let while_the_companion_goes_on = session.server.arrivals_within(seconds(45));
    assert_done(&ran_with(&mut hook));
    assert_done(&ran_with(&mut command_in_the_session(
        S,
        computer,
        ["list"],
    )));
    assert!(said_in(&while_the_companion_goes_on).contains(&ASKED_FOR_A_WORK));
    drop(accompanied);
    let said = session.said();
    said.iter().filter(|said| said.contains("\"left\"")).count()
}

#[test]
fn the_next_start() {
    thread::scope(|scope| {
        scope.spawn(|| {
            let replies = vec![Reply::without_a_work(), Reply::of(500, "")];
            assert_eq!(leavings_that_arrive_when(false, replies), 1);
        });
        scope.spawn(|| {
            let replies = vec![Reply::without_a_work()];
            assert_eq!(leavings_that_arrive_when(true, replies), 0);
        });
    });
}
