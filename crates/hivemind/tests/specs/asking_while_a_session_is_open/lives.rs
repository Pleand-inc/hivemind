#![cfg(test)]

use std::fs;
use std::process::Command;
use std::thread;
use std::time::Duration;

use hivemind::process::Process;
use hivemind::requests::SessionStep;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, OpenSession, quick_companion_on};
use crate::processes::{LONGEST_WAIT, is_running};
use crate::quick_watcher::{heartbeats_in, quick_watcher_on, said_in, seconds, watching};
use crate::server::{ASKED_FOR_A_WORK, Reply, heartbeat_of, told_a_session_of};
use crate::session::Session;
use crate::work::{ANOTHER_WORK, W};

const END_OF_A_COMPANION: Duration = Duration::from_secs(12);

fn assert_that_nothing_arrives_for(time: Duration, session: &Session) {
    assert_eq!(said_in(&session.server.arrivals_within(time)), [""; 0]);
}

#[test]
fn the_session_ends() {
    let ways = [
        OpenSession::ends,
        OpenSession::is_killed,
        OpenSession::ends_and_is_not_collected,
    ];
    thread::scope(|scope| {
        for ends in ways {
            scope.spawn(move || {
                let session = Session::that_waits_for_a_work();
                let mut open = Accompanied::on(&session.computer);
                assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);

                ends(&mut open.session);

                open.wait_for_the_end_of_the_companion(END_OF_A_COMPANION);
                assert_that_nothing_arrives_for(seconds(40), &session);
                let lock = session
                    .computer
                    .lock_of_the_companion_of(&open.session.process);
                assert!(!lock.exists());
            });
        }
    });
}

#[test]
fn the_session_ends_between_the_last_look_and_the_one_at_which_a_round_is_due() {
    let session = Session::that_waits_for_a_work();
    let mut open = Accompanied::quickly_on(&session.computer);
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
    thread::sleep(seconds(25));

    open.session.is_killed();

    assert_that_nothing_arrives_for(seconds(40), &session);
    assert!(!open.has_its_companion());
}

#[test]
fn another_process_has_the_number() {
    let session = Session::that_waits_for_a_work();
    let other = OpenSession::new();
    let of_the_session = Process {
        began: other.process.began - 1,
        ..other.process.clone()
    };
    let mut command = quick_companion_on(&session.computer, &of_the_session);
    let mut open = other.accompanied_by(&mut command);

    open.wait_for_the_end_of_the_companion(END_OF_A_COMPANION);

    assert!(is_running(&open.session.number()));
    assert_that_nothing_arrives_for(seconds(40), &session);
}

#[test]
fn a_session_that_is_paused() {
    let session = Session::that_waits_for_a_work();
    let mut open = Accompanied::quickly_on(&session.computer);
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);

    let status = Command::new("kill")
        .args(["-STOP", &open.session.number()])
        .status()
        .unwrap();
    assert!(status.success());
    thread::sleep(seconds(30));

    assert!(open.has_its_companion());
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
}

#[test]
fn the_session_ends_in_the_middle_of_a_round() {
    let agent = TestAgent::that_starts_a_session_after("echo yes | tell started\nsleep 5");
    let session = Session::of_a_server_that_goes_on_after(vec![Reply::with_w()], agent);
    let mut open = Accompanied::on(&session.computer);
    session.agent.told("started");

    open.session.is_killed();

    let step = told_a_session_of(W);
    let arrivals = session
        .server
        .arrivals_until(&step, Duration::from_secs(30));
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK, &step]);
    open.wait_for_the_end_of_the_companion(END_OF_A_COMPANION);
    assert!(is_running(&session.agent.process_of_the_session()));
    let heartbeat = heartbeat_of(W);
    let arrivals = session
        .server
        .arrivals_until(&heartbeat, Duration::from_secs(75));
    assert_eq!(said_in(&arrivals), [heartbeat]);
}

#[test]
fn the_file_of_the_lock_is_removed() {
    let session = Session::that_waits_for_a_work();
    let mut open = Accompanied::quickly_on(&session.computer);
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
    let lock = session
        .computer
        .lock_of_the_companion_of(&open.session.process);

    fs::remove_file(&lock).unwrap();
    fs::write(&lock, "of the next companion").unwrap();

    open.wait_for_the_end_of_the_companion(seconds(60));
    assert!(is_running(&open.session.number()));
    assert_eq!(fs::read_to_string(lock).unwrap(), "of the next companion");
    assert_that_nothing_arrives_for(seconds(40), &session);
}

#[test]
fn the_last_session_was_closed() {
    let session = Session::that_waits_for_a_work();
    let of_the_earlier_work = session.agent.leaves_a_session();
    session.computer.holds_a_session_of(W, of_the_earlier_work);
    session.computer.change_the_record_of(W, |record| {
        record.steps.keep(&SessionStep::WorkCompleted);
        record.steps.count_the_first_that_waits_as_told();
    });
    let mut watcher = watching(&session.computer, &mut quick_watcher_on(&session.computer));
    let two = [(); 2].map(|()| Accompanied::quickly_on(&session.computer));
    session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    for mut open in two {
        open.session.is_killed();
        open.wait_for_the_end_of_the_companion(END_OF_A_COMPANION);
    }
    session.server.arrivals_since_the_last_look();

    session.server.gets(Reply::with_another_work());

    let arrivals = session.server.arrivals_within(seconds(90));
    assert!(!arrivals.is_empty());
    assert_eq!(heartbeats_in(&arrivals).len(), arrivals.len());
    assert!(watcher.still_runs());
    assert_eq!(session.agent.works_started(), [""; 0]);
    let _opened_later = Accompanied::quickly_on(&session.computer);
    session
        .server
        .arrivals_until(&told_a_session_of(ANOTHER_WORK), LONGEST_WAIT);
    assert_eq!(session.agent.works_started(), [ANOTHER_WORK]);
}
