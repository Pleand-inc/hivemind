#![cfg(test)]

use std::fs;
use std::os::unix::process::CommandExt;
use std::time::Duration;

use hivemind::record::State;
use hivemind::requests::Reason;

use crate::processes::{is_running, kill, wait_until};
use crate::runs::{ran_with, start, watcher_on};
use crate::server::Reply;
use crate::session::Session;
use crate::work::{ANOTHER_WORK, THIRD_WORK, W};

const OF_AN_EARLIER_PROGRAM: &str = "2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22";
const RECORD_OF_AN_EARLIER_PROGRAM: &str = r#"{"id":"2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22","asks":"Move the button","state":"started","told":true}"#;

fn that_took_w() -> Session {
    let session = Session::not_started_yet_with(vec![Reply::with_w(), Reply::taken()]);
    assert_eq!(session.takes_work().status, Some(0));
    session
}

#[test]
fn two_watchers() {
    let session = that_took_w();
    let watcher = session.computer.watcher_of(W);

    let second = ran_with(&mut watcher_on(&session.computer, W));

    assert_eq!(second.status, Some(1));
    assert!(
        second.lasted < Duration::from_secs(2),
        "{:?}",
        second.lasted
    );
    assert!(second.errors().contains("is watched already"));
    assert_eq!(session.computer.watcher_of(W), watcher);
}

#[test]
fn a_watcher_after_one_that_was_killed() {
    let session = that_took_w();
    let killed = session.computer.watcher_of(W);
    kill(&killed);
    wait_until("the end of the watcher", || !is_running(&killed));

    let watcher = start(watcher_on(&session.computer, W).process_group(0));

    let process = watcher.process().to_string();
    wait_until("the lock", || {
        session.computer.watchers_of(W) == [process.as_str()]
    });
    watcher.killed();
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
