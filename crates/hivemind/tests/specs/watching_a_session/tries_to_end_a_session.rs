#![cfg(test)]

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use hivemind::moment::millisecond_of;

use crate::agent::END_THE_SESSION_OF_THE_LAST_WORD;
use crate::processes::{is_running, wait_until};
use crate::quick_watcher::{
    heartbeats_in, quick_time_of_the_day, said_beside_heartbeats_in, seconds,
};
use crate::server::{Replies, Reply, heartbeat_of, told_the_end_of_the_session_of};
use crate::session::Session;
use crate::work::W;

const NOTE_A_TRY: &str = r#"echo tried >> "$here/tries""#;

fn session_whose_time_is_over() -> Session {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    });
    session.computer.change_the_record_of(W, |record| {
        record.ends_at = Some(millisecond_of(quick_time_of_the_day()));
    });
    session
}

fn end_it_with(program: &Path, session: &Session) {
    session
        .computer
        .ends_sessions_with(&[program.to_str().unwrap()]);
}

fn wait_for_tries(count: usize, session: &Session) -> Instant {
    wait_until("a try", || {
        session.agent.words_of_the_stops().len() >= count
    });
    Instant::now()
}

fn assert_that_heartbeats_alone_go_on(session: &Session) {
    let heartbeat = heartbeat_of(W);
    let mut arrivals = session.server.arrivals_until(&heartbeat, seconds(85));
    arrivals.extend(session.server.arrivals_until(&heartbeat, seconds(85)));
    assert_eq!(heartbeats_in(&arrivals).len(), arrivals.len());
}

fn assert_tried_again_after(script: &str) {
    let session = session_whose_time_is_over();
    end_it_with(&session.agent.ends_sessions_with(script), &session);
    let _watcher = session.is_watched();

    let first = wait_for_tries(1, &session);
    let gone = wait_for_tries(2, &session) - first;

    assert!((seconds(58)..seconds(82)).contains(&gone), "{gone:?}");
    assert_that_heartbeats_alone_go_on(&session);
}

#[test]
fn the_program_says_that_it_ended_the_session_and_did_not() {
    assert_tried_again_after("echo stopped 7c5dcf5d");
}

#[test]
fn the_program_fails() {
    assert_tried_again_after("exit 1");
}

#[test]
fn the_program_is_not_there() {
    let session = session_whose_time_is_over();
    end_it_with(&session.agent.folder().join("stop"), &session);
    let _watcher = session.is_watched();
    assert_that_heartbeats_alone_go_on(&session);

    session.agent.ends_sessions_with(NOTE_A_TRY);

    wait_for_tries(1, &session);
}

#[test]
fn the_program_takes_its_time() {
    let session = session_whose_time_is_over();
    let script = format!("sleep 5\n{END_THE_SESSION_OF_THE_LAST_WORD}");
    end_it_with(&session.agent.ends_sessions_with(&script), &session);

    let watcher = session.is_watched();

    let end = told_the_end_of_the_session_of(W);
    let arrivals = session.server.arrivals_until(&end, Duration::from_secs(20));
    assert_eq!(said_beside_heartbeats_in(&arrivals), [end]);
    assert_eq!(watcher.ended().status, Some(0));
    assert_eq!(session.agent.words_of_the_stops().len(), 1);
}

#[test]
fn the_program_does_not_end() {
    let session = session_whose_time_is_over();
    let script = "sleep 60 &\necho \"$$ $!\" | tell of-the-stop\nwait";
    end_it_with(&session.agent.ends_sessions_with(script), &session);
    let _watcher = session.is_watched();
    let started = wait_for_tries(1, &session);
    let both = session.agent.told("of-the-stop");
    let processes: Vec<_> = both.split_whitespace().collect();
    assert_eq!(processes.len(), 2);

    thread::sleep(Duration::from_secs(8).saturating_sub(started.elapsed()));
    for process in &processes {
        assert!(is_running(process), "{process}");
    }
    thread::sleep(Duration::from_secs(13).saturating_sub(started.elapsed()));
    for process in processes {
        assert!(!is_running(process), "{process}");
    }

    assert_that_heartbeats_alone_go_on(&session);
}
