#![cfg(test)]

use std::process;
use std::thread;
use std::time::{Duration, Instant};

use hivemind::process::Process;

use crate::agent::TestAgent;
use crate::processes::{is_running, kill, wait_until};
use crate::quick_watcher::said_in;
use crate::runs::{computer_of, ran_on, start, watcher_on};
use crate::server::{Reply, TestServer, told_the_end_of_the_session_of};
use crate::session::Session;
use crate::work::{ANOTHER_WORK, W};

#[test]
fn a_session_that_ends_beside_one_that_lives() {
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
    assert_eq!(ran_on(&computer).status, Some(0));
    let [ends, lives] = [W, ANOTHER_WORK].map(|work| computer.watcher_of(work));
    let sessions = agent.processes_of_the_sessions();
    server.arrivals_since_the_last_look();

    kill(&sessions[0]);
    let killed = Instant::now();

    let end = told_the_end_of_the_session_of(W);
    let arrivals = server.arrivals_until(&end, Duration::from_secs(40));
    assert_eq!(said_in(&arrivals), [end]);
    let gone = arrivals[0].at - killed;
    let limits = Duration::from_secs(19)..Duration::from_secs(40);
    assert!(limits.contains(&gone), "{gone:?}");
    wait_until("the end of the watcher", || !is_running(&ends));
    assert!(arrivals[0].at.elapsed() < Duration::from_secs(20));
    assert!(is_running(&lives));
    assert!(is_running(&sessions[1]));
    assert_eq!(agent.works_started(), [W, ANOTHER_WORK]);
}

#[test]
fn another_process_has_the_number() {
    let of_this_test = Process::with_the_number(process::id()).unwrap();
    let of_another_moment = Process {
        began: of_this_test.began - 1,
        ..of_this_test.clone()
    };
    let of_an_earlier_start_of_the_computer = Process {
        boot: Some("an earlier one".to_owned()),
        ..of_this_test
    };

    thread::scope(|scope| {
        for process in [of_another_moment, of_an_earlier_start_of_the_computer] {
            scope.spawn(|| {
                let session = Session::with(vec![Reply::taken()]);
                session.computer.holds_a_session_of(W, process);

                let began = Instant::now();
                let watcher = start(&mut watcher_on(&session.computer, W));

                let end = told_the_end_of_the_session_of(W);
                let arrivals = session.server.arrivals_until(&end, Duration::from_secs(28));
                assert_eq!(said_in(&arrivals), [end]);
                let gone = arrivals[0].at - began;
                assert!(gone >= Duration::from_secs(20), "{gone:?}");
                assert_eq!(watcher.ended().status, Some(0));
            });
        }
    });
}
