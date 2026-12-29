#![cfg(test)]

use std::time::Duration;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, within_a_pause_of};
use crate::processes::LONGEST_WAIT;
use crate::quick_watcher::{said_in, seconds};
use crate::runs::computer_of;
use crate::server::{ASKED_FOR_A_WORK, Arrival, Reply, told_as_completed};
use crate::session::{Session, assert_taken};
use crate::timed_rounds::TimedRounds;
use crate::work::W;

fn first_question_in(session: &Session) -> Arrival {
    let mut arrivals = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK]);
    arrivals.remove(0)
}

fn assert_asked_once_more_after_the_pause_since(first: &Arrival, session: &Session) {
    let gone = first_question_in(session).at - first.at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
    let arrivals = session.server.arrivals_within(seconds(28));
    assert_eq!(said_in(&arrivals), [""; 0]);
}

#[test]
fn another_companion_ends_its_round_right_before_this_one_has_the_lock() {
    let rounds = TimedRounds::of(Session::that_waits_for_a_work());

    rounds.look_while_another_round_ends_at(0);

    let arrivals = rounds.session.server.arrivals_since_the_last_look();
    assert_eq!(arrivals, [""; 0]);
    assert!(rounds.makes_a_round_at(30));
}

#[test]
fn no_run_begins_before_the_end_of_a_round_is_written() {
    let rounds = TimedRounds::of(Session::that_waits_for_a_work());

    assert!(rounds.holds_the_lock_of_the_run_while_it_writes_the_end_of_a_round_at(0));
}

#[test]
fn two_sessions_open_at_the_same_moment() {
    let session = Session::that_waits_for_a_work();

    let _two = [(); 2].map(|()| Accompanied::quickly_on(&session.computer));

    let first = first_question_in(&session);
    assert_asked_once_more_after_the_pause_since(&first, &session);
}

#[test]
fn two_rounds_are_due_while_a_command_tells_a_step() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::taken_after(Duration::from_secs(8))],
        TestAgent::that_starts_a_session(),
    );
    session.computer.told_the_start_of(W, State::Started);
    let command = session.starts(&["complete", W]);
    assert_eq!(session.server.next_arrival(), told_as_completed(W));

    let _two = [(); 2].map(|()| Accompanied::quickly_on(&session.computer));

    let first = first_question_in(&session);
    assert_taken(&command.ended());
    assert_asked_once_more_after_the_pause_since(&first, &session);
}

#[test]
fn the_session_of_the_one_that_asked_is_closed() {
    let session = Session::that_waits_for_a_work();
    let mut asked = Accompanied::quickly_on(&session.computer);
    let first = first_question_in(&session);
    let _other = Accompanied::quickly_on(&session.computer);

    asked.session.is_killed();

    assert_asked_once_more_after_the_pause_since(&first, &session);
}

#[test]
fn the_companion_is_killed_while_it_asks() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::silence()],
        TestAgent::that_starts_a_session(),
    );
    let mut asks = Accompanied::quickly_on(&session.computer);
    let first = first_question_in(&session);
    let _other = Accompanied::quickly_on(&session.computer);

    asks.loses_its_companion();

    assert_asked_once_more_after_the_pause_since(&first, &session);
}

#[test]
fn two_persons_at_once() {
    let session = Session::that_waits_for_a_work();
    let of_the_other_person = computer_of(&session.server, &session.agent);
    assert!(of_the_other_person.set_key(b"k-77b2").status.success());

    let both = [&session.computer, &of_the_other_person].map(Accompanied::quickly_on);

    let arrivals = session.server.arrivals_within(seconds(28));
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK; 2]);
    drop(both);
    let mut keys: Vec<_> = session
        .server
        .seen()
        .requests
        .iter()
        .map(|request| request.header("authorization").unwrap().to_owned())
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, ["Bearer k-3f9a", "Bearer k-77b2"]);
}
