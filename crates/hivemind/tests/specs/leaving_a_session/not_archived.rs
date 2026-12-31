#![cfg(test)]

use std::fs::File;
use std::process;
use std::thread;
use std::time::Instant;

use hivemind::accompanied_session::AccompaniedSession;
use hivemind::process::Process;

use super::{THE_PERSON_LEFT, assert_ends_without_a_word, ended_for};
use crate::bridges::{
    ArchivedSession, Bridge, OTHER, T, assert_has_no_note_of_an_end, assert_lets_go_of_t,
    is_told_the_end_of_t, waits_for_a_sign_of_t, with_the_signs_of_t_in, without_works_answered,
};
use crate::companions::{Accompanied, OpenSession, hook_on, quick_companion_on};
use crate::computer::PROGRAM;
use crate::processes::LONGEST_WAIT;
use crate::quick_watcher::{said_in, seconds};
use crate::runs::{Started, start};
use crate::session::Session;
use crate::signs_of_a_session::{GONE, sign_of, within};

fn assert_that_the_works_stay_held(mut companion: Started, session: &Session) {
    let start = Instant::now();
    while companion.still_runs() {
        assert!(start.elapsed() < LONGEST_WAIT, "the companion did not end");
        thread::sleep(seconds(1));
    }
    assert_that_nothing_arrives(session);
    assert_has_no_note_of_an_end(&session.computer);
}

fn assert_that_nothing_arrives(session: &Session) {
    let arrivals = session.server.arrivals_within(seconds(5));
    assert_eq!(said_in(&arrivals), [""; 0]);
}

#[test]
fn the_bridge_ends_right_after_its_session() {
    let mut bridge = Bridge::with_a_session();
    let session = with_the_signs_of_t_in(&bridge.session);
    let companion = start(&mut quick_companion_on(&session.computer, &bridge.session));
    waits_for_a_sign_of_t(&session);

    is_told_the_end_of_t(&session.computer, &bridge.session);
    bridge.ends_its_session();
    assert_eq!(session.server.next_arrival(), sign_of(T, GONE));
    bridge.is_stopped();

    assert_that_the_works_stay_held(companion, &session);
}

#[test]
fn the_bridge_ends_before_its_session() {
    let mut bridge = Bridge::with_a_session();
    let session = without_works_answered(Vec::new());
    let companion = start(&mut quick_companion_on(&session.computer, &bridge.session));
    session.computer.waits_for_the_end_of_the_round();

    bridge.is_stopped();
    is_told_the_end_of_t(&session.computer, &bridge.session);
    bridge.ends_its_session();

    assert_that_the_works_stay_held(companion, &session);
}

#[test]
fn another_process_has_the_number_of_the_bridge() {
    let mut open = OpenSession::new();
    let of_this_test = Process::with_the_number(process::id()).unwrap();
    let of_another_moment = Process {
        began: of_this_test.began + 1,
        ..of_this_test.clone()
    };
    let [under_this_test, under_another] =
        [of_this_test, of_another_moment].map(|bridge| AccompaniedSession {
            process: open.process.clone(),
            started_by: Some(bridge),
            lock_of_the_companion: File::open(PROGRAM).unwrap(),
        });
    assert!(!under_this_test.ended_before_the_one_that_started_it());

    open.ends();

    assert!(under_this_test.ended_before_the_one_that_started_it());
    assert!(!under_another.ended_before_the_one_that_started_it());
}

#[test]
fn a_process_that_is_killed() {
    let mut killed = ArchivedSession::before_its_end(without_works_answered(Vec::new()));

    killed.open.session.is_killed();

    killed.open.wait_for_the_end_of_the_companion(within(12));
    assert_that_nothing_arrives(&killed.session);
}

#[test]
fn a_session_through_a_bridge_that_is_left_at_its_prompt() {
    let mut left = ArchivedSession::before_its_end(without_works_answered(Vec::new()));

    assert_ends_without_a_word(&ended_for(THE_PERSON_LEFT, &mut left.hook()));
    left.open.session.ends();

    assert_lets_go_of_t(&left.leavings_until_the_companion_ended());
}

#[test]
fn a_terminal_that_was_closed() {
    let session = without_works_answered(Vec::new());
    let mut closed = Accompanied::quickly_on(&session.computer);
    let mut hook = hook_on(&session.computer, &closed.session.process);

    assert_ends_without_a_word(&ended_for(OTHER, &mut hook));
    closed.session.ends();

    closed.wait_for_the_end_of_the_companion(within(12));
    assert_that_nothing_arrives(&session);
}
