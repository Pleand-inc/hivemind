#![cfg(test)]

use std::fs;
use std::ops::Range;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use hivemind::moment::{Moment, millisecond_of};
use hivemind::requests::SessionStep;
use hivemind::time_of_a_session::TriesToEndASession;

use crate::agent::{END_THE_SESSION_OF_THE_LAST_WORD, copy_a_program};
use crate::processes::{is_running, kill, wait_until};
use crate::quick_watcher::{
    heartbeats_in, quick_time_of_the_day, quick_watcher_on, said_beside_heartbeats_in, seconds,
    watching,
};
use crate::server::{Replies, Reply, told_the_end_of_the_session_of};
use crate::session::Session;
use crate::work::{KEY, W};

const HOUR: Duration = Duration::from_hours(1);
const TELL_THE_FOLDER_AND_THE_END_OF_THE_INPUT: &str = "
pwd -P | tell folder
cat
echo ended | tell input";
const WRITE_DOWN_WHAT_IT_GETS: &str = r#"
{ printf '%s\n' "$@"; env; PATH="$PATH:/usr/sbin" lsof -nP -Fn -a -p $$; } | tell gets"#;

fn session_that_has(quick_seconds: u64) -> Session {
    let session = session_without_an_end();
    let end = quick_time_of_the_day() + Duration::from_secs(quick_seconds);
    session.computer.change_the_record_of(W, |record| {
        record.ends_at = Some(millisecond_of(end));
    });
    session
}

fn session_without_an_end() -> Session {
    Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    })
}

fn whose_stops_run(script: &str, session: Session) -> Session {
    let program = session.agent.ends_sessions_with(script);
    session
        .computer
        .ends_sessions_with(&[program.to_str().unwrap(), "a $HOME b"]);
    session
}

fn wait_for_stops(count: usize, session: &Session) {
    wait_until("the program that ends the session", || {
        session.agent.words_of_the_stops().len() >= count
    });
}

fn assert_that_one_stop_comes_in(limits: Range<u64>, session: &Session, began: Instant) {
    wait_for_stops(1, session);
    let gone = began.elapsed();
    assert!(
        (seconds(limits.start)..seconds(limits.end)).contains(&gone),
        "{gone:?}"
    );
    assert_eq!(session.agent.words_of_the_stops(), ["a $HOME b|7c5dcf5d|"]);
}

fn moment_after(on_the_steady_clock: Duration, by_the_day: Duration) -> Moment {
    let began = Moment::now();
    Moment {
        on_the_steady_clock: began.on_the_steady_clock + on_the_steady_clock,
        by_the_day: began.by_the_day + by_the_day,
    }
}

fn tries_after_an_hour() -> TriesToEndASession {
    TriesToEndASession::from_the_millisecond(Some(millisecond_of(SystemTime::now() + HOUR)))
}

#[test]
fn the_time_is_over() {
    let script =
        format!("{TELL_THE_FOLDER_AND_THE_END_OF_THE_INPUT}\n{END_THE_SESSION_OF_THE_LAST_WORD}");
    let mut another = Command::new("sleep")
        .arg("300")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let began = Instant::now();
    let session = whose_stops_run(&script, session_that_has(120));
    session.agent.lists("0a1b2c3d", another.id());
    let _watcher = session.is_watched();

    assert_that_one_stop_comes_in(120..140, &session, began);

    let end = told_the_end_of_the_session_of(W);
    let arrivals = session.server.arrivals_until(&end, seconds(50));
    assert_eq!(said_beside_heartbeats_in(&arrivals), [end]);
    assert_eq!(session.agent.told("folder"), "/\n");
    assert_eq!(session.agent.told("input"), "ended\n");
    assert!(another.try_wait().unwrap().is_none());
    another.kill().unwrap();
    another.wait().unwrap();
}

#[test]
fn a_work_without_a_time() {
    let session = whose_stops_run(END_THE_SESSION_OF_THE_LAST_WORD, session_without_an_end());
    let _watcher = session.is_watched();

    let arrivals = session.server.arrivals_within(seconds(200));

    assert_eq!(session.agent.words_of_the_stops(), [""; 0]);
    assert_eq!(heartbeats_in(&arrivals).len(), arrivals.len());
}

#[test]
fn the_computer_slept() {
    assert!(tries_after_an_hour().begin_one_at(moment_after(Duration::from_secs(10), 2 * HOUR)));
}

#[test]
fn the_time_of_the_day_was_set_back() {
    let mut tries = tries_after_an_hour();

    assert!(!tries.begin_one_at(moment_after(2 * HOUR, Duration::from_secs(3_590))));
    assert!(tries.begin_one_at(moment_after(2 * HOUR + Duration::from_secs(10), HOUR)));
}

#[test]
fn another_watcher_after_the_first() {
    let began = Instant::now();
    let session = whose_stops_run(END_THE_SESSION_OF_THE_LAST_WORD, session_that_has(120));
    let first = session.is_watched();
    thread::sleep(seconds(30));
    first.killed();
    thread::sleep(seconds(30));

    let _watcher = session.is_watched();

    assert_that_one_stop_comes_in(120..140, &session, began);
}

#[test]
fn the_session_was_replaced() {
    let began = Instant::now();
    let session = whose_stops_run(END_THE_SESSION_OF_THE_LAST_WORD, session_that_has(60));
    let _watcher = session.is_watched();
    kill(&session.agent.process_of_the_session());
    let second = session.agent.leaves_a_session().number.to_string();

    assert_that_one_stop_comes_in(60..80, &session, began);

    wait_until("the end of the second process", || !is_running(&second));
}

#[test]
fn the_work_ended_before() {
    let began = Instant::now();
    let session = whose_stops_run(END_THE_SESSION_OF_THE_LAST_WORD, session_that_has(60));
    session.computer.change_the_record_of(W, |record| {
        record.steps.keep(&SessionStep::WorkCompleted);
        record.steps.count_the_first_that_waits_as_told();
    });
    let watcher = session.is_watched();

    assert_that_one_stop_comes_in(60..80, &session, began);

    assert_eq!(watcher.ended().status, Some(0));
    let arrivals = session.server.arrivals_within(Duration::ZERO);
    assert_eq!(said_beside_heartbeats_in(&arrivals), [""; 0]);
}

#[test]
fn the_time_is_over_while_the_settings_cannot_be_used() {
    let session = whose_stops_run("", session_that_has(60));
    let _watcher = session.is_watched();
    let another = session.agent.folder().join("another-stop");
    session
        .agent
        .write(&another, r#"printf '%s' "$1" | tell stopped-by-another"#);
    session.computer.replace_in_the_settings(
        &format!("{:?}, \"a $HOME b\"", session.agent.folder().join("stop")),
        &format!("{another:?}"),
    );
    thread::sleep(seconds(20));

    fs::remove_file(session.computer.settings_file()).unwrap();

    assert_eq!(session.agent.told("stopped-by-another"), "7c5dcf5d");
    assert_eq!(session.agent.words_of_the_stops(), [""; 0]);
}

#[test]
fn no_program_that_ends_a_session_is_named() {
    let session = session_that_has(10);
    let program = session
        .agent
        .ends_sessions_with(END_THE_SESSION_OF_THE_LAST_WORD);
    copy_a_program(&program, &session.agent.folder().join("claude"));
    let mut command = quick_watcher_on(&session.computer);
    command.env("PATH", session.agent.path_that_finds_it());

    let _watcher = watching(&session.computer, &mut command);

    wait_for_stops(1, &session);
    assert_eq!(session.agent.words_of_the_stops(), ["stop|7c5dcf5d|"]);
}

#[test]
fn what_the_program_that_ends_a_session_gets() {
    let session = whose_stops_run(WRITE_DOWN_WHAT_IT_GETS, session_that_has(0));

    let _watcher = session.is_watched();

    let gets = session.agent.told("gets");
    for gotten in ["7c5dcf5d", "HOME=", "n/dev/null"] {
        assert!(gets.contains(gotten), "{gotten}: {gets}");
    }
    assert!(!gets.contains(KEY));
}
