#![cfg(test)]

use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process;
use std::thread;
use std::time::Duration;

use hivemind::process::Process;
use hivemind::requests::SessionStep;
use tempfile::TempDir;

use super::in_step::{WatcherInStep, watchers_in_step};
use crate::computer::address_with;
use crate::processes::{kill, wait_until};
use crate::quick_watcher::{assert_that_from_one_heartbeat_to_the_next_go, said_in, watching};
use crate::runs::watcher_on;
use crate::server::{
    Replies, Reply, Then, answer, heartbeat_of, told_a_pull_request_of, told_a_session_of,
    told_as_completed,
};
use crate::session::{Session, answered_with, assert_kept_for_later, assert_taken};
use crate::work::{ANOTHER_WORK, W};

pub const OTHER: &str = W;
pub const WATCHED: &str = ANOTHER_WORK;
const COMPLETE_THE_OTHER: [&str; 2] = ["complete", OTHER];

pub struct HeldBack {
    around: TempDir,
}

pub struct PassedOver {
    pub watcher: WatcherInStep,
    pub said_meanwhile: Vec<(u64, String)>,
}

impl HeldBack {
    pub fn new() -> Self {
        Self {
            around: tempfile::tempdir().unwrap(),
        }
    }

    fn end(&self) -> PathBuf {
        self.around.path().join("answers")
    }

    pub fn answer(&self, status: u16) -> Reply {
        Reply {
            at_once: Vec::new(),
            then: Then::OnceThereIs(self.end(), answer(status, "")),
        }
    }

    pub fn is_answered(&self) {
        fs::write(self.end(), "").unwrap();
    }
}

fn process_that_outlives_the_test() -> Process {
    Process::with_the_number(process::id()).unwrap()
}

pub fn session_of_two_works(replies: Vec<Reply>) -> Session {
    let session = Session::with(replies);
    session
        .computer
        .holds_a_session_of(WATCHED, process_that_outlives_the_test());
    session
}

pub fn session_beside_another_that_lives(replies: Vec<Reply>) -> Session {
    let session = session_of_two_works(replies);
    session
        .computer
        .holds_a_session_of(OTHER, process_that_outlives_the_test());
    session
}

pub fn passed_over_beside(words: &[&str], held_back: &HeldBack, session: &Session) -> PassedOver {
    let [mut watcher] = watchers_in_step(&session.computer, [WATCHED]);
    watcher.said_until(59, &session.server);
    let other = session.starts(words);
    session.server.next();
    let said_meanwhile = watcher.said_until(68, &session.server);
    held_back.is_answered();
    other.ended();
    PassedOver {
        watcher,
        said_meanwhile,
    }
}

fn told_the_pull_request(number: usize) -> String {
    told_a_pull_request_of(WATCHED, &address_with(number))
}

#[test]
fn a_command_of_another_work_is_at_work() {
    let held_back = HeldBack::new();
    let session = session_of_two_works(vec![held_back.answer(204), Reply::taken()]);
    session.computer.keeps_pull_requests_of(WATCHED, 1);

    let mut passed = passed_over_beside(&COMPLETE_THE_OTHER, &held_back, &session);

    assert_eq!(passed.said_meanwhile, [(60, heartbeat_of(WATCHED))]);
    assert_eq!(
        passed.watcher.said_until(120, &session.server),
        [(69, told_the_pull_request(1)), (120, heartbeat_of(WATCHED))]
    );
}

#[test]
fn a_run_ends_at_a_step_of_another_work() {
    let held_back = HeldBack::new();
    let session = session_of_two_works(vec![held_back.answer(500), Reply::taken()]);
    session.computer.keeps_pull_requests_of(OTHER, 1);
    session.computer.keeps_pull_requests_of(WATCHED, 1);

    let mut passed = passed_over_beside(&["take"], &held_back, &session);

    assert_eq!(passed.said_meanwhile, [(60, heartbeat_of(WATCHED))]);
    assert_eq!(
        passed.watcher.said_until(70, &session.server),
        [(69, told_the_pull_request(1))]
    );
}

#[test]
fn the_other_one_told_the_step() {
    let held_back = HeldBack::new();
    let session = session_of_two_works(vec![held_back.answer(204), Reply::taken()]);
    session.computer.keeps_pull_requests_of(WATCHED, 1);

    let mut passed = passed_over_beside(&["complete", WATCHED], &held_back, &session);

    assert_eq!(passed.said_meanwhile, [(60, heartbeat_of(WATCHED))]);
    assert_eq!(
        passed.watcher.said_until(135, &session.server),
        [
            (69, told_as_completed(WATCHED)),
            (120, heartbeat_of(WATCHED))
        ]
    );
}

#[test]
fn the_server_does_not_take_the_step_from_the_other_one() {
    let held_back = HeldBack::new();
    let session = session_of_two_works(vec![held_back.answer(500), Reply::taken()]);
    session.computer.keeps_pull_requests_of(WATCHED, 1);

    let mut passed = passed_over_beside(&["take"], &held_back, &session);

    assert_eq!(passed.said_meanwhile, [(60, heartbeat_of(WATCHED))]);
    assert_eq!(
        passed.watcher.said_until(120, &session.server),
        [(69, told_the_pull_request(1)), (120, heartbeat_of(WATCHED))]
    );
}

#[test]
fn a_step_that_the_server_refuses_after_the_other_one_told_those_before_it() {
    let held_back = HeldBack::new();
    let after_the_first = answered_with(&[500, 204]);
    let session = session_of_two_works([vec![held_back.answer(204)], after_the_first].concat());
    let [first, second] = [1, 2].map(address_with);
    let mut passed = passed_over_beside(&["link", WATCHED, &first], &held_back, &session);
    assert_eq!(passed.watcher.said_until(70, &session.server), []);

    assert_kept_for_later(&session.runs(&["link", WATCHED, &second]));

    assert_eq!(session.server.next_arrival(), told_the_pull_request(2));
    assert_eq!(
        passed.watcher.said_until(120, &session.server),
        [
            (120, told_the_pull_request(2)),
            (120, heartbeat_of(WATCHED))
        ]
    );
}

#[test]
fn several_steps_were_passed_over() {
    let held_back = HeldBack::new();
    let session = session_of_two_works(vec![held_back.answer(204), Reply::taken(), Reply::taken()]);
    session.computer.keeps_pull_requests_of(WATCHED, 1);
    session.computer.change_the_record_of(WATCHED, |record| {
        record.steps.keep(&SessionStep::WorkCompleted);
    });

    let mut passed = passed_over_beside(&COMPLETE_THE_OTHER, &held_back, &session);

    assert_eq!(
        passed.watcher.said_until(71, &session.server),
        [
            (69, told_the_pull_request(1)),
            (69, told_as_completed(WATCHED))
        ]
    );
}

#[test]
fn the_server_does_not_take_the_step_that_was_passed_over() {
    let held_back = HeldBack::new();
    let after_the_command = answered_with(&[500, 204, 204]);
    let session = session_of_two_works([vec![held_back.answer(204)], after_the_command].concat());
    session.computer.keeps_pull_requests_of(WATCHED, 2);

    let mut passed = passed_over_beside(&COMPLETE_THE_OTHER, &held_back, &session);

    assert_eq!(
        passed.watcher.said_until(120, &session.server),
        [
            (69, told_the_pull_request(1)),
            (120, told_the_pull_request(1)),
            (120, told_the_pull_request(2)),
            (120, heartbeat_of(WATCHED))
        ]
    );
}

#[test]
fn the_next_heartbeat_is_due_while_the_step_is_told() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: [
            vec![Reply::taken_after(Duration::from_secs(9)); 6],
            vec![Reply::silence(); 2],
        ]
        .concat(),
    });
    session.computer.keeps_pull_requests_of(W, 1);
    session.computer.kept_pull_requests_of(ANOTHER_WORK, 5);
    let _watcher = watching(
        &session.computer,
        watcher_on(&session.computer, W).process_group(0),
    );
    thread::sleep(Duration::from_secs(55));

    let command = session.starts(&["complete", ANOTHER_WORK]);

    let heartbeat = heartbeat_of(W);
    let first = session
        .server
        .arrivals_until(&heartbeat, Duration::from_secs(20));
    let second = session
        .server
        .arrivals_until(&heartbeat, Duration::from_secs(95));
    assert_taken(&command.ended());
    let arrivals: Vec<_> = first
        .into_iter()
        .chain(second)
        .filter(|arrival| arrival.said.contains(W))
        .collect();
    let step = told_a_pull_request_of(W, &address_with(1));
    assert_eq!(said_in(&arrivals), [&heartbeat, &step, &step, &heartbeat]);
    let limits = Duration::from_secs(60)..Duration::from_secs(95);
    assert_that_from_one_heartbeat_to_the_next_go(&limits, &arrivals);
}

#[test]
fn the_step_of_the_start_was_passed_over() {
    let held_back = HeldBack::new();
    let session = session_of_two_works(vec![held_back.answer(204), Reply::taken()]);
    session
        .computer
        .change_the_record_of(WATCHED, |record| record.told = false);

    let mut passed = passed_over_beside(&COMPLETE_THE_OTHER, &held_back, &session);

    assert_eq!(passed.said_meanwhile, []);
    assert_eq!(
        passed.watcher.said_until(120, &session.server),
        [
            (69, told_a_session_of(WATCHED)),
            (120, heartbeat_of(WATCHED))
        ]
    );
}

#[test]
fn another_watcher_tells_a_step() {
    let held_back = HeldBack::new();
    let session = session_beside_another_that_lives(vec![held_back.answer(204), Reply::taken()]);
    for work in [OTHER, WATCHED] {
        session.computer.keeps_pull_requests_of(work, 1);
    }
    let [mut first, mut second] = watchers_in_step(&session.computer, [OTHER, WATCHED]);
    for watcher in [&mut first, &mut second] {
        watcher.said_until(59, &session.server);
    }

    first.begins_a_second();
    let step_of_the_first = session.server.next_arrival();
    let said_meanwhile = second.said_until(63, &session.server);
    held_back.is_answered();
    first.ends_its_second();
    let heartbeat_of_the_first = session.server.arrivals_since_the_last_look();

    assert_eq!(
        step_of_the_first,
        told_a_pull_request_of(OTHER, &address_with(1))
    );
    assert_eq!(said_meanwhile, [(60, heartbeat_of(WATCHED))]);
    assert_eq!(heartbeat_of_the_first, [heartbeat_of(OTHER)]);
    assert_eq!(
        second.said_until(120, &session.server),
        [(64, told_the_pull_request(1)), (120, heartbeat_of(WATCHED))]
    );
    assert_eq!(
        first.said_until(120, &session.server),
        [(120, heartbeat_of(OTHER))]
    );
}

#[test]
fn another_watcher_writes_the_process_of_its_session_down() {
    let session = session_of_two_works(vec![Reply::taken()]);
    session.computer.keeps_pull_requests_of(WATCHED, 1);
    let replaced = session.agent.leaves_a_session();
    session.computer.holds_a_session_of(OTHER, replaced);
    let [mut writer, mut watcher] = watchers_in_step(&session.computer, [OTHER, WATCHED]);
    for watcher in [&mut writer, &mut watcher] {
        watcher.said_until(59, &session.server);
    }
    kill(&session.agent.process_of_the_session());
    let process = session.agent.leaves_a_session();
    let records = File::open(session.computer.folder().join("works")).unwrap();
    records.lock().unwrap();

    writer.begins_a_second();
    wait_until("the turn of the writer", || {
        session.computer.own().holds_a_lock("telling.lock").unwrap()
    });
    let said_meanwhile = watcher.said_until(60, &session.server);
    records.unlock().unwrap();
    writer.ends_its_second();
    session.server.arrivals_since_the_last_look();

    assert_eq!(said_meanwhile, [(60, heartbeat_of(WATCHED))]);
    assert_eq!(
        watcher.said_until(62, &session.server),
        [(61, told_the_pull_request(1))]
    );
    let written = session.computer.record_of(OTHER).session.unwrap();
    assert_eq!(written.process, process);
}

#[test]
fn the_session_ended_after_its_steps_were_passed_over() {
    let held_back = HeldBack::new();
    let after_the_command = answered_with(&[500, 204, 204]);
    let session = session_of_two_works([vec![held_back.answer(204)], after_the_command].concat());
    let process = session.agent.leaves_a_session();
    session.computer.holds_a_session_of(WATCHED, process);
    session.computer.keeps_pull_requests_of(WATCHED, 1);
    let [mut watcher] = watchers_in_step(&session.computer, [WATCHED]);
    watcher.said_until(59, &session.server);
    let command = session.starts(&COMPLETE_THE_OTHER);
    session.server.next();
    let said_meanwhile = watcher.said_until(69, &session.server);
    kill(&session.agent.process_of_the_session());
    assert_eq!(watcher.said_until(89, &session.server), []);

    watcher.begins_a_second();
    held_back.is_answered();
    watcher.ends_its_second();

    assert_taken(&command.ended());
    assert_eq!(said_meanwhile, [(60, heartbeat_of(WATCHED))]);
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [told_the_pull_request(1)]
    );
}
