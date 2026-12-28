#![cfg(test)]

use std::fs;
use std::time::Duration;

use hivemind::record::State;
use hivemind::requests::Reason;

use crate::quick_watcher::{assert_that_from_one_heartbeat_to_the_next_go, heartbeats_in, seconds};
use crate::runs::{ran_with, watcher_on};
use crate::server::{Replies, heartbeat_of};
use crate::session::Session;
use crate::work::{ANOTHER_WORK, THIRD_WORK, W};

const OF_AN_EARLIER_PROGRAM: &str = "2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22";
const RECORD_OF_AN_EARLIER_PROGRAM: &str = r#"{"id":"2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22","asks":"Move the button","state":"started","told":true}"#;

#[test]
fn two_watchers() {
    let session = Session::that_lives_with(Replies::default());
    let mut watcher = session.is_watched();

    let second = ran_with(&mut watcher_on(&session.computer, W));

    assert_eq!(second.status, Some(1));
    assert!(
        second.lasted < Duration::from_secs(2),
        "{:?}",
        second.lasted
    );
    assert!(second.errors().contains("is watched already"));
    let arrivals = session.server.arrivals_within(seconds(210));
    assert_eq!(heartbeats_in(&arrivals).len(), 3, "{arrivals:#?}");
    assert_that_from_one_heartbeat_to_the_next_go(&(seconds(60)..seconds(75)), &arrivals);
    assert!(watcher.still_runs());
}

#[test]
fn a_watcher_after_one_that_was_killed() {
    let session = Session::that_lives_with(Replies::default());
    session.is_watched().killed();

    let _watcher = session.is_watched();

    session.server.arrivals_until(&heartbeat_of(W), seconds(75));
}

#[test]
fn nothing_to_watch() {
    let session = Session::not_started_yet_with(Vec::new());
    session
        .computer
        .told_the_start_of(ANOTHER_WORK, State::Failed(Reason::AgentFailed));
    fs::write(
        session.computer.record_file(OF_AN_EARLIER_PROGRAM),
        RECORD_OF_AN_EARLIER_PROGRAM,
    )
    .unwrap();

    for (word, says) in [
        (THIRD_WORK, "holds no such work"),
        ("../settings", "holds no such work"),
        (ANOTHER_WORK, "No session of the work"),
        (OF_AN_EARLIER_PROGRAM, "No session of the work"),
    ] {
        let ran = ran_with(&mut watcher_on(&session.computer, word));

        assert_eq!(ran.status, Some(1), "{word}");
        assert!(ran.lasted < Duration::from_secs(2), "{word}");
        assert!(ran.errors().contains(word), "{word}: {}", ran.errors());
        assert!(ran.errors().contains(says), "{word}: {}", ran.errors());
    }
    assert_eq!(session.said(), [""; 0]);
}
