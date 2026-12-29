#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, OpenSession, quick_companion_on, within_a_pause_of};
use crate::computer::{Computer, mode_of};
use crate::processes::{LONGEST_WAIT, wait_until};
use crate::quick_watcher::{said_in, seconds};
use crate::server::{ASKED_FOR_A_WORK, Reply, told_a_failed_start_of};
use crate::session::{Session, answered_with};
use crate::timed_rounds::TimedRounds;
use crate::work::{ANSWER_WITHOUT_A_WORK, W};

fn session_answered(replies: Vec<Reply>) -> Session {
    Session::of_a_server_that_goes_on_after(replies, TestAgent::that_starts_a_session())
}

fn assert_that_no_request_arrives_for(time: Duration, session: &Session) {
    assert_eq!(said_in(&session.server.arrivals_within(time)), [""; 0]);
}

#[test]
fn every_session_is_closed_and_one_is_opened() {
    let of_the_first = TimedRounds::of(session_answered(answered_with(&[500; 4])));
    for second in [0, 60, 180] {
        assert!(of_the_first.makes_a_round_at(second));
    }

    let of_the_next = TimedRounds::of(of_the_first.session);

    assert!(!of_the_next.makes_a_round_at(200));
    assert!(!of_the_next.makes_a_round_at(419));
    assert!(of_the_next.makes_a_round_at(420));
    assert!(!of_the_next.makes_a_round_at(719));
    assert!(of_the_next.makes_a_round_at(720));
}

#[test]
fn a_server_that_wants_to_be_asked_late() {
    let session = session_answered(vec![Reply::with_retry_after(
        "600",
        200,
        ANSWER_WITHOUT_A_WORK,
    )]);
    let mut first = Accompanied::quickly_on(&session.computer);
    session.next_question();
    wait_until("the end of the round", || {
        session
            .computer
            .text_of_the_last_round()
            .contains(r#""pause":600"#)
    });
    first.session.is_killed();
    first.loses_its_companion();

    for _ in 0..3 {
        let _open = Accompanied::quickly_on(&session.computer);
        assert_that_no_request_arrives_for(seconds(45), &session);
    }
    let _open = Accompanied::quickly_on(&session.computer);

    session.computer.moves_the_time_of_the_day_by(600);
    let arrivals = session.server.arrivals_within(seconds(29));
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK]);
}

#[test]
fn a_round_that_was_cut_off() {
    let session = session_answered(vec![Reply::silence()]);
    let mut open = Accompanied::quickly_on(&session.computer);
    let first = session.next_question();

    open.loses_its_companion();
    let _another = Accompanied::quickly_on(&session.computer);

    let arrivals = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK]);
    let gone = arrivals[0].at - first.at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
}

fn no_file_of_a_round_can_be_written(computer: &Computer) -> PathBuf {
    let folder = computer.folder().join("round.json.new");
    fs::create_dir(&folder).unwrap();
    folder
}

#[test]
fn nothing_can_be_written() {
    let session = Session::that_waits_for_a_work();
    let hindrance = no_file_of_a_round_can_be_written(&session.computer);
    let two = [(); 2].map(|()| Accompanied::quickly_on(&session.computer));
    assert_that_no_request_arrives_for(seconds(40), &session);

    fs::remove_dir(hindrance).unwrap();

    let limit = within_a_pause_of(0).end;
    let arrivals = session.server.arrivals_within(limit);
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK]);
    for mut open in two {
        assert!(open.has_its_companion());
    }
}

#[test]
fn the_folder_of_hivemind_is_a_file_for_a_time() {
    let session = Session::that_waits_for_a_work();
    let mut open = Accompanied::quickly_on(&session.computer);
    session.next_question();
    session.computer.waits_for_the_end_of_the_round();
    let folder = session.computer.folder();
    let aside = session.computer.home().join("aside");
    fs::rename(&folder, &aside).unwrap();
    fs::write(&folder, "").unwrap();
    assert_that_no_request_arrives_for(seconds(60), &session);
    assert!(open.has_its_companion());

    fs::remove_file(&folder).unwrap();
    fs::rename(&aside, &folder).unwrap();

    session.next_question();
}

#[test]
fn the_end_of_a_round_cannot_be_written() {
    let agent = TestAgent::that_runs("mkdir \"$HOME/.hivemind/round.json.new\"\nexit 1");
    let session = Session::of_a_server_that_goes_on_after(vec![Reply::with_w()], agent);
    let mut open = Accompanied::quickly_on(&session.computer);
    session.next_question();
    assert_eq!(
        session.server.next_arrival(),
        told_a_failed_start_of(W, "agent-failed")
    );
    assert_that_no_request_arrives_for(seconds(60), &session);
    assert!(open.has_its_companion());

    fs::remove_dir(session.computer.folder().join("round.json.new")).unwrap();

    let limit = within_a_pause_of(0).end;
    session.server.arrivals_until(ASKED_FOR_A_WORK, limit);
}

#[test]
fn what_is_on_the_disk_is_broken() {
    let session = Session::that_waits_for_a_work();
    let file = session.computer.file_of_the_last_round();
    fs::write(&file, "{").unwrap();
    let open = OpenSession::new();
    let mut companion = quick_companion_on(&session.computer, &open.process);
    let _open = open.accompanied_by(&mut companion);

    let arrivals = session.server.arrivals_within(Duration::from_secs(3));

    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK]);
    let next = session.next_question();
    let gone = next.at - arrivals[0].at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
    assert_eq!(mode_of(&file), 0o600);
}

#[test]
fn a_round_says_that_it_did_not_end_until_it_ended() {
    let session = session_answered(vec![Reply::taken_after(Duration::from_secs(3))]);
    session.computer.kept_pull_requests_of(W, 1);

    let _open = Accompanied::quickly_on(&session.computer);

    session.server.next_arrival();
    let met = session.computer.text_of_the_last_round();
    assert!(met.contains("did not end yet"), "{met}");
    session.next_question();
    wait_until("the end of the round", || {
        session
            .computer
            .text_of_the_last_round()
            .contains("The server has no work")
    });
}
