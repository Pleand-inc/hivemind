#![cfg(test)]

use std::fs;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};

use hivemind::record::State;
use hivemind::requests::{Reason, SessionStep};
use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::processes::{kill, processes_with_the_file};
use crate::quick_watcher::{said_in, watching};
use crate::runs::{
    computer_of, copy_of_hivemind_in, in_the_environment_of_a_test, ran_on, ran_with, run_of,
};
use crate::server::{
    ASKED_FOR_A_WORK, Replies, Reply, TestServer, Then, answer, heartbeat_of, told_a_session_of,
    told_the_end_of_the_session_of,
};
use crate::session::Session;
use crate::work::{
    ANOTHER_WORK, ANSWER_WITHOUT_A_WORK, FOURTH_WORK, KEY, OF_AN_EARLIER_PROGRAM,
    RECORD_OF_AN_EARLIER_PROGRAM, THIRD_WORK, W,
};

fn session_whose_watcher_was_killed(replies: Vec<Reply>) -> Session {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: replies,
    });
    session.is_watched().killed();
    session
}

#[test]
fn the_watcher_was_killed_and_the_session_lives() {
    let session = session_whose_watcher_was_killed(vec![Reply::without_a_work()]);

    let ran = session.takes_work();

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    session.computer.watcher_of(W);
    let heartbeat = heartbeat_of(W);
    let arrivals = session
        .server
        .arrivals_until(&heartbeat, Duration::from_secs(75));
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK, &heartbeat]);
}

#[test]
fn the_server_is_slow_to_answer_the_run() {
    let session = session_whose_watcher_was_killed(vec![Reply {
        at_once: Vec::new(),
        then: Then::After(Duration::from_secs(8), answer(200, ANSWER_WITHOUT_A_WORK)),
    }]);
    let mut run = session.starts_to_take_work();
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);

    session.computer.watcher_of(W);

    assert!(run.still_runs());
    assert_eq!(run.ended().status, Some(0));
}

#[test]
fn the_computer_was_started_again() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::with_another_work(),
        Reply::taken(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(0));
    kill(&computer.watcher_of(W));
    kill(&agent.process_of_the_session());
    server.arrivals_since_the_last_look();
    let began = Instant::now();

    let ran = ran_on(&computer);

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    let end = told_the_end_of_the_session_of(W);
    let left = Duration::from_secs(40).saturating_sub(began.elapsed());
    let arrivals = server.arrivals_until(&end, left);
    assert_eq!(
        said_in(&arrivals),
        [ASKED_FOR_A_WORK, &told_a_session_of(ANOTHER_WORK), &end]
    );
    let asked = arrivals[0].at - began;
    assert!(asked < Duration::from_secs(5), "{asked:?}");
    assert_eq!(agent.works_started(), [W, ANOTHER_WORK]);
}

#[test]
fn records_that_need_no_watcher() {
    let around = TempDir::new().unwrap();
    let hivemind = copy_of_hivemind_in(around.path());
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::without_a_work()],
    });
    let computer = &session.computer;
    for (work, step) in [
        (ANOTHER_WORK, SessionStep::WorkCompleted),
        (THIRD_WORK, SessionStep::SessionEnded),
    ] {
        computer.holds_a_session_of(work, session.agent.leaves_a_session());
        computer.change_the_record_of(work, |record| {
            record.steps.keep(&step);
            record.steps.count_the_first_that_waits_as_told();
        });
    }
    computer.told_the_start_of(FOURTH_WORK, State::Failed(Reason::AgentFailed));
    fs::write(
        computer.record_file(OF_AN_EARLIER_PROGRAM),
        RECORD_OF_AN_EARLIER_PROGRAM,
    )
    .unwrap();
    let mut watcher = Command::new(&hivemind);
    watcher.args(["session", "watch", W]);
    let mut watcher = in_the_environment_of_a_test(computer, watcher);
    let watcher = watching(computer, watcher.process_group(0));

    let ran = ran_with(&mut run_of(&hivemind, computer));

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    assert_eq!(
        processes_with_the_file(&hivemind),
        [watcher.process().to_string()]
    );
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [ASKED_FOR_A_WORK]
    );
}

#[test]
fn a_missing_watcher_cannot_be_started() {
    let session = session_whose_watcher_was_killed(vec![Reply::without_a_work()]);
    let watchers = session.computer.folder_of_the_watchers();
    fs::remove_dir_all(&watchers).unwrap();
    fs::write(&watchers, "").unwrap();

    let ran = session.takes_work();

    let errors = ran.errors();
    assert_eq!(ran.status, Some(1), "{errors}");
    assert!(
        errors.contains(&format!("Nothing watches the session of the work {W}")),
        "{errors}"
    );
    assert!(!errors.contains(KEY), "{errors}");
    assert_eq!(session.said(), [ASKED_FOR_A_WORK]);
}

#[test]
fn the_taking_is_off() {
    let session = session_whose_watcher_was_killed(Vec::new());
    session
        .computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false"#);

    session.takes_work();

    assert_eq!(session.computer.watchers_of(W), [""; 0]);
}

#[test]
fn a_record_that_cannot_be_read_holds_back_no_watcher_of_another_work() {
    let session = session_whose_watcher_was_killed(Vec::new());
    for work in [ANOTHER_WORK, OF_AN_EARLIER_PROGRAM] {
        fs::write(session.computer.record_file(work), "{").unwrap();
    }

    let ran = session.takes_work();

    assert_eq!(ran.status, Some(1));
    session.computer.watcher_of(W);
    assert_eq!(session.said(), [""; 0]);
}
