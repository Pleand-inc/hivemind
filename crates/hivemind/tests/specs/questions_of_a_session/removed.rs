#![cfg(test)]

use std::time::Instant;

use crate::companions::{OpenSession, ROOM_OF_A_BUSY_COMPUTER};
use crate::hook_of_claude_code::PROCESS;
use crate::quick_watcher::seconds;
use crate::runs::start_with;
use crate::session_at_a_question::{ALLOWS, SessionAtAQuestion, assert_ended_with, event};
use crate::work::{ANOTHER_WORK, W};

#[test]
fn the_session_ends() {
    let mut waiting = SessionAtAQuestion::new();
    let another = OpenSession::new();
    waiting
        .session
        .computer
        .holds_a_session_of(ANOTHER_WORK, another.process.clone());
    let watcher = waiting.session.is_watched();
    waiting.two_that_ended_at_the_same_moment();
    let of_the_second_work = start_with(
        &event(),
        waiting
            .hook_that_runs(["ask", ANOTHER_WORK])
            .env(PROCESS, another.number()),
    );
    let question = waiting.told_question();
    let questions = waiting.session.computer.folder().join("questions");
    assert!(questions.join(W).exists());

    waiting.open.ends();
    let gone = Instant::now();

    assert_eq!(watcher.ended().status, Some(0));
    assert!(gone.elapsed() < seconds(60) + ROOM_OF_A_BUSY_COMPUTER);
    assert!(!questions.join(W).exists());
    waiting.session.server.web_says(r#""allow""#, &question);
    assert_ended_with(ALLOWS, &of_the_second_work.ended());
}

#[test]
fn a_hook_that_is_just_starting_keeps_its_lock() {
    let waiting = SessionAtAQuestion::new();
    let hook = waiting.asks();
    let ended = waiting.told_question();
    hook.killed();
    let files = waiting.session.computer.own().folder("questions").folder(W);
    let name = format!("{ANOTHER_WORK}.lock");
    let that_starts = files.lock_unless_held(&name).unwrap().unwrap();

    waiting.questions().remove_those_whose_hook_ended().unwrap();

    assert!(!waiting.file_of(&ended).exists());
    assert!(files.holds_a_lock(&name).unwrap());
    drop(that_starts);
    waiting.questions().remove_those_whose_hook_ended().unwrap();
    assert!(!files.path().exists());
}

#[test]
fn a_session_without_a_question_has_nothing_to_remove() {
    let waiting = SessionAtAQuestion::new();

    waiting.questions().remove_those_whose_hook_ended().unwrap();

    let questions = waiting.session.computer.folder().join("questions");
    assert!(!questions.exists());
}
