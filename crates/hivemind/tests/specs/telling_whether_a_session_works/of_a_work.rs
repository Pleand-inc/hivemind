#![cfg(test)]

use std::fs;

use hivemind::requests::SessionStep;

use crate::processes::LONGEST_WAIT;
use crate::quick_watcher::{said_in, seconds};
use crate::session_on_the_record::{PRINTED, S};
use crate::signs_of_a_session::{IDLE, ListedSession, SessionWithSigns, sign_of, within};
use crate::work::{ANOTHER_WORK, W};

const FIRST_PART_OF_S: &str = "f06b9564";

#[test]
fn the_session_of_a_work_with_a_companion() {
    let named_by_its_process = ListedSession::new();
    let process = named_by_its_process.open.process.clone();
    named_by_its_process
        .session
        .computer
        .holds_a_session_of(W, process);
    let [named_by_its_id, named_by_the_whole_id] = [FIRST_PART_OF_S, S].map(|id| {
        let listed = ListedSession::new();
        listed.session.computer.holds_the_id_of_a_session_of(W, id);
        listed
    });

    for listed in [named_by_its_process, named_by_its_id, named_by_the_whole_id] {
        listed.is_listed_with("busy");
        let mut signs = listed.timed();

        assert_eq!(signs.says_from_to(0, 20), []);
    }
}

#[test]
fn a_record_of_another_session() {
    let mut signs = ListedSession::new().timed();
    signs
        .session
        .computer
        .holds_the_id_of_a_session_of(W, PRINTED);

    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);
}

#[test]
fn a_record_that_comes_later() {
    for ends in [false, true] {
        let SessionWithSigns { session, mut open } = ListedSession::new().gets_a_quick_companion();
        assert_eq!(session.server.next_arrival(), sign_of(S, IDLE));

        session.computer.holds_the_id_of_a_session_of(W, S);
        if ends {
            open.session.is_killed();
            open.wait_for_the_end_of_the_companion(LONGEST_WAIT);
        } else {
            session.lists_s_with("busy", &open.session.process);
        }

        let arrivals = session.server.arrivals_within(within(17));
        assert_eq!(said_in(&arrivals), [""; 0], "{ends}");
    }
}

#[test]
fn the_session_of_a_work_that_ended_is_resumed() {
    let listed = ListedSession::new();
    let computer = &listed.session.computer;
    computer.holds_the_id_of_a_session_of(W, FIRST_PART_OF_S);
    computer.change_the_record_of(W, |record| {
        record.steps.keep(&SessionStep::SessionEnded);
        record.steps.count_the_first_that_waits_as_told();
    });
    let mut signs = listed.gets_a_quick_companion();

    let arrivals = signs.session.server.arrivals_within(seconds(25));

    assert_eq!(said_in(&arrivals), [""; 0]);
    assert!(signs.open.has_its_companion());
}

#[test]
fn a_record_that_cannot_be_read() {
    let mut signs = ListedSession::new().timed();
    let computer = &signs.session.computer;
    computer.holds_the_id_of_a_session_of(ANOTHER_WORK, PRINTED);
    fs::write(computer.record_file(ANOTHER_WORK), "{").unwrap();

    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);
}
