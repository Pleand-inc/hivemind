#![cfg(test)]

use std::process::{self, Command};
use std::thread;
use std::time::Duration;

use hivemind::moment::Moment;
use hivemind::process::Process;
use hivemind::watch::{Act, Watch};

use crate::processes::kill;
use crate::quick_watcher::{
    assert_that_from_one_heartbeat_to_the_next_go, heartbeats_in, said_in, seconds,
};
use crate::server::{
    Replies, Reply, heartbeat_of, told_as_completed, told_the_end_of_the_session_of,
};
use crate::session::{Session, assert_taken};
use crate::work::W;

#[test]
fn four_minutes() {
    let session = Session::that_lives_with(Replies::default());
    let _watcher = session.is_watched();

    let arrivals = session.server.arrivals_within(seconds(250));

    assert!((3..=4).contains(&arrivals.len()), "{arrivals:#?}");
    assert_eq!(heartbeats_in(&arrivals).len(), arrivals.len());
    assert_that_from_one_heartbeat_to_the_next_go(&(seconds(60)..seconds(75)), &arrivals);
}

#[test]
fn a_session_that_does_nothing() {
    thread::scope(|scope| {
        for is_paused in [false, true] {
            scope.spawn(move || {
                let session = Session::that_lives_with(Replies::default());
                if is_paused {
                    let status = Command::new("kill")
                        .args(["-STOP", &session.agent.process_of_the_session()])
                        .status()
                        .unwrap();
                    assert!(status.success());
                }
                let _watcher = session.is_watched();

                let arrivals = session.server.arrivals_within(seconds(220));

                assert!(arrivals.len() >= 3, "{is_paused}: {arrivals:#?}");
                assert_eq!(heartbeats_in(&arrivals).len(), arrivals.len());
            });
        }
    });
}

#[test]
fn a_heartbeat_is_due_60_seconds_after_the_last_one_was_due() {
    let began = Moment::now();
    let mut watch = Watch::begun_at(began, Process::with_the_number(process::id()).unwrap());
    let after = |gone: u64| Moment {
        on_the_steady_clock: began.on_the_steady_clock + Duration::from_secs(gone),
        by_the_day: began.by_the_day,
    };

    let acts = [59, 60, 119, 125, 184, 185].map(|gone| {
        watch.look(|| None);
        watch.act_at(after(gone), || true)
    });

    assert_eq!(
        acts,
        [
            Act::Wait,
            Act::SendAHeartbeat,
            Act::Wait,
            Act::SendAHeartbeat,
            Act::Wait,
            Act::SendAHeartbeat
        ]
    );
}

#[test]
fn the_clock_that_counted_more_decides() {
    let hour = Duration::from_secs(3_600);
    let began = Moment::now();
    for (gone, by_the_day, act) in [
        (59, began.by_the_day, Act::Wait),
        (3, began.by_the_day + 2 * hour, Act::SendAHeartbeat),
        (60, began.by_the_day - hour, Act::SendAHeartbeat),
    ] {
        let this_process = Process::with_the_number(process::id()).unwrap();
        let mut watch = Watch::begun_at(began, this_process);
        let on_the_steady_clock = began.on_the_steady_clock + Duration::from_secs(gone);

        watch.look(|| None);

        let now = Moment {
            on_the_steady_clock,
            by_the_day,
        };
        assert_eq!(watch.act_at(now, || true), act, "{gone}");
    }
}

#[test]
fn a_look_that_finds_no_process() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    });
    let _watcher = session.is_watched();
    session.server.arrivals_until(&heartbeat_of(W), seconds(75));
    thread::sleep(seconds(53));

    kill(&session.agent.process_of_the_session());

    let end = told_the_end_of_the_session_of(W);
    let arrivals = session.server.arrivals_until(&end, seconds(40));
    assert_eq!(said_in(&arrivals), [end]);
}

#[test]
fn the_session_lives_on_after_the_end_of_its_work() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    });
    let _watcher = session.is_watched();
    assert_taken(&session.ends_with("complete"));

    let arrivals = session.server.arrivals_within(seconds(150));

    assert_eq!(arrivals[0].said, told_as_completed(W));
    assert_eq!(heartbeats_in(&arrivals[1..]).len(), arrivals.len() - 1);
    assert!(arrivals.len() >= 3, "{arrivals:#?}");
}
