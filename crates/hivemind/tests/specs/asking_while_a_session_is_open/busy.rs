#![cfg(test)]

use std::fs;

use hivemind::load::Load;
use hivemind::process_on_linux::load_of_the_last_minute_in;
use hivemind::record::State;
use hivemind::requests::SessionStep;
use tempfile::TempDir;

use super::enough_at_work::has_a_session_at_work_that_is_watched;
use crate::agent::TestAgent;
use crate::computer::address_with;
use crate::server::{Reply, told_a_pull_request_of, told_as_completed, told_as_failed};
use crate::session::{Session, answered_with};
use crate::timed_rounds::TimedRounds;
use crate::work::{ANOTHER_WORK, W};

const fn ten_processors_with(of_the_last_minute: f64) -> Load {
    Load {
        of_the_last_minute,
        processors: 10,
    }
}

const BUSY: fn() -> Option<Load> = || Some(ten_processors_with(90.0));

fn with_the_limit(limit: &str, session: &Session) {
    session
        .computer
        .replace_in_the_settings(r#""load":1000,"#, limit);
}

fn a_round_with(limit: &str, load: fn() -> Option<Load>) -> TimedRounds {
    let session = Session::that_waits_for_a_work();
    with_the_limit(limit, &session);
    session.server.gets(Reply::with_w());
    let mut rounds = TimedRounds::of(session);
    rounds.have_the_load(load);
    assert!(rounds.makes_a_round_at(0));
    rounds
}

fn assert_that_it_asks_with(limit: &str, load: fn() -> Option<Load>) {
    let rounds = a_round_with(limit, load);
    assert_eq!(rounds.session.agent.works_started(), [W], "{limit}");
}

fn assert_that_it_does_not_ask_with(limit: &str, load: fn() -> Option<Load>) -> String {
    let rounds = a_round_with(limit, load);
    let arrivals = rounds.session.server.arrivals_since_the_last_look();
    assert_eq!(arrivals, [""; 0], "{limit}");
    rounds.session.computer.text_of_the_last_round()
}

#[test]
fn the_edge_of_the_load() {
    let limit = r#""load":3,"#;
    assert_that_it_asks_with(limit, || Some(ten_processors_with(29.9)));

    let at_the_limit = assert_that_it_does_not_ask_with(limit, || Some(ten_processors_with(30.0)));
    let far_above_it = assert_that_it_does_not_ask_with(limit, BUSY);

    for (met, load) in [(at_the_limit, "is 3.0 "), (far_above_it, "is 9.0 ")] {
        for part in [load, r#""load\" is 3."#] {
            assert!(met.contains(part), "{part}: {met}");
        }
    }
}

#[test]
fn a_busy_computer_with_enough_sessions_at_work_is_told_with_both() {
    let session = Session::that_waits_for_a_work();
    with_the_limit(r#""load":3,"#, &session);
    let _watched = has_a_session_at_work_that_is_watched(W, &session);
    let mut rounds = TimedRounds::of(session);
    rounds.have_the_load(BUSY);

    assert!(rounds.makes_a_round_at(0));

    let met = rounds.session.computer.text_of_the_last_round();
    for part in ["concurrent", W, "is 9.0 "] {
        assert!(met.contains(part), "{part}: {met}");
    }
}

#[test]
fn the_lowest_load() {
    let limit = r#""load":1,"#;
    assert_that_it_asks_with(limit, || Some(ten_processors_with(9.9)));
    assert_that_it_does_not_ask_with(limit, || Some(ten_processors_with(10.0)));
}

#[test]
fn no_load_is_named() {
    assert_that_it_asks_with("", || Some(ten_processors_with(19.9)));
    assert_that_it_does_not_ask_with("", || Some(ten_processors_with(20.0)));
}

#[test]
fn the_operating_system_gives_no_load() {
    assert_that_it_asks_with(r#""load":1,"#, || None);
}

#[test]
fn the_load_that_linux_gives() {
    let processes = TempDir::new().unwrap();
    assert_eq!(load_of_the_last_minute_in(processes.path()), None);
    fs::write(
        processes.path().join("loadavg"),
        "0.10 90.00 95.00 3/1204 88172\n",
    )
    .unwrap();

    let load = load_of_the_last_minute_in(processes.path()).unwrap();

    assert!((0.09..0.11).contains(&load), "{load}");
}

#[cfg(target_os = "macos")]
#[test]
fn the_load_that_macos_gives() {
    use std::process::Command;

    let load_of_sysctl = || {
        let output = Command::new("/usr/sbin/sysctl")
            .args(["-n", "vm.loadavg"])
            .env("LC_ALL", "C")
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        text.split_ascii_whitespace()
            .nth(1)
            .unwrap()
            .parse::<f64>()
            .unwrap()
    };
    let before = load_of_sysctl();
    let load = Load::of_this_computer().unwrap().of_the_last_minute;
    let after = load_of_sysctl();

    let lowest = before.min(after) - 0.01;
    let highest = before.max(after) + 0.01;
    assert!(
        (lowest..=highest).contains(&load),
        "{before} {load} {after}"
    );
}

#[test]
fn the_computer_gets_free() {
    let session = Session::that_waits_for_a_work();
    with_the_limit(r#""load":3,"#, &session);
    session.server.gets(Reply::with_w());
    let mut rounds = TimedRounds::of(session);
    rounds.have_the_load(BUSY);

    rounds.assert_that_rounds_are_followed_by_pauses_of(&[30, 30, 30]);
    assert_eq!(
        rounds.session.server.arrivals_since_the_last_look(),
        [""; 0]
    );
    rounds.have_the_load(|| Some(ten_processors_with(1.0)));

    assert!(rounds.makes_a_round_at(90));
    assert_eq!(rounds.session.agent.works_started(), [W]);
}

#[test]
fn steps_wait_while_the_computer_is_busy() {
    let session = Session::that_waits_for_a_work();
    with_the_limit(r#""load":3,"#, &session);
    let computer = &session.computer;
    computer.kept_pull_requests_of(W, 1);
    computer.change_the_record_of(W, |record| {
        record.steps.keep(&SessionStep::WorkCompleted);
    });
    computer.told_the_start_of(ANOTHER_WORK, State::Started);
    computer.change_the_record_of(ANOTHER_WORK, |record| {
        record.steps.keep(&SessionStep::WorkFailed);
    });
    let mut rounds = TimedRounds::of(session);
    rounds.have_the_load(BUSY);

    assert!(rounds.makes_a_round_at(0));

    assert_eq!(
        rounds.session.server.arrivals_since_the_last_look(),
        [
            told_a_pull_request_of(W, &address_with(1)),
            told_as_completed(W),
            told_as_failed(ANOTHER_WORK)
        ]
    );
}

#[test]
fn the_server_is_away_while_the_computer_is_busy() {
    let session = Session::of_a_server_that_goes_on_after(
        answered_with(&[500, 500]),
        TestAgent::that_starts_a_session(),
    );
    with_the_limit(r#""load":3,"#, &session);
    session.computer.kept_pull_requests_of(W, 1);
    let mut rounds = TimedRounds::of(session);
    rounds.have_the_load(BUSY);

    rounds.assert_that_rounds_are_followed_by_pauses_of(&[60, 120]);
}

#[test]
fn a_person_takes_a_work_while_the_limit_is_the_lowest() {
    let session = Session::that_waits_for_a_work();
    with_the_limit(r#""load":1,"#, &session);
    session.server.gets(Reply::with_w());

    let run = session.takes_work();

    assert_eq!(run.status, Some(0), "{}", run.errors());
    assert_eq!(run.output, format!("{W}\n"));
}
