#![cfg(test)]

use std::thread;
use std::time::{Duration, Instant};

use super::in_step::watchers_in_step;
use crate::computer::address_with;
use crate::quick_watcher::{
    assert_that_from_one_heartbeat_to_the_next_go, heartbeats_in, said_in, seconds,
};
use crate::server::{
    ASKED_FOR_A_WORK, Replies, Reply, Then, answer, heartbeat_of, told_a_pull_request_of,
    told_as_completed,
};
use crate::session::{
    P, Session, answered_with, assert_kept_for_later, assert_taken, each_command_with_its_step,
};
use crate::work::{ANSWER_WITHOUT_A_WORK, W};

fn that_answers_the_steps_with(replies: Vec<Reply>) -> Session {
    Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: replies,
    })
}

#[test]
fn steps_wait() {
    let session = that_answers_the_steps_with(vec![
        Reply::closed(),
        Reply::closed(),
        Reply::taken(),
        Reply::taken(),
    ]);
    let _watcher = session.is_watched();
    assert_kept_for_later(&session.links(P));
    assert_kept_for_later(&session.ends_with("complete"));
    session.server.arrivals_since_the_last_look();

    let arrivals = session.server.arrivals_until(&heartbeat_of(W), seconds(75));

    assert_eq!(
        said_in(&arrivals),
        [
            told_a_pull_request_of(W, P),
            told_as_completed(W),
            heartbeat_of(W)
        ]
    );
}

#[test]
fn a_later_step_still_waits() {
    let session = that_answers_the_steps_with(answered_with(&[500; 5]));
    let _watcher = session.is_watched();
    assert_kept_for_later(&session.links(P));
    assert_kept_for_later(&session.ends_with("complete"));
    session.server.arrivals_since_the_last_look();

    let arrivals = session.server.arrivals_within(seconds(210));

    let before_each_heartbeat = [told_a_pull_request_of(W, P), heartbeat_of(W)];
    assert_eq!(said_in(&arrivals), vec![before_each_heartbeat; 3].concat());
    assert_that_from_one_heartbeat_to_the_next_go(&(seconds(60)..seconds(85)), &arrivals);
}

#[test]
fn a_run_is_at_work() {
    let session = that_answers_the_steps_with(vec![
        Reply::taken(),
        Reply {
            at_once: Vec::new(),
            then: Then::After(seconds(40), answer(200, ANSWER_WITHOUT_A_WORK)),
        },
    ]);
    session.computer.keeps_pull_requests_of(W, 1);
    let _watcher = session.is_watched();
    thread::sleep(seconds(40));

    let mut run = session.starts_to_take_work();

    let mut arrivals = session.server.arrivals_until(&heartbeat_of(W), seconds(40));
    assert!(run.still_runs());
    assert_eq!(run.ended().status, Some(0));
    arrivals.extend(session.server.arrivals_within(seconds(75)));
    assert_eq!(
        said_in(&arrivals),
        [
            &told_a_pull_request_of(W, &address_with(1)),
            ASKED_FOR_A_WORK,
            &heartbeat_of(W),
            &heartbeat_of(W)
        ]
    );
}

#[test]
fn a_command_is_at_work() {
    let session = that_answers_the_steps_with(vec![Reply::taken_after(seconds(9)); 4]);
    session.computer.keeps_pull_requests_of(W, 3);
    let _watcher = session.is_watched();
    thread::sleep(seconds(45));

    let mut command = session.starts(&["complete", W]);

    let mut arrivals = session.server.arrivals_until(&heartbeat_of(W), seconds(36));
    assert!(command.still_runs());
    assert_taken(&command.ended());
    arrivals.extend(session.server.arrivals_within(seconds(75)));
    let heartbeats = heartbeats_in(&arrivals).len();
    let steps: Vec<_> = said_in(&arrivals)
        .into_iter()
        .filter(|said| *said != heartbeat_of(W))
        .collect();
    assert_eq!(heartbeats, 2);
    assert_eq!(
        steps,
        [
            told_a_pull_request_of(W, &address_with(1)),
            told_a_pull_request_of(W, &address_with(2)),
            told_a_pull_request_of(W, &address_with(3)),
            told_as_completed(W)
        ]
    );
}

fn assert_told_once_after_the_step_of_the_watcher(command: &[&str], step: &str) {
    let session = that_answers_the_steps_with(vec![
        Reply::taken_after(Duration::from_secs(5)),
        Reply::taken(),
    ]);
    session.computer.keeps_pull_requests_of(W, 1);
    let _watcher = session.is_watched();
    let first = told_a_pull_request_of(W, &address_with(1));
    let told = session.server.arrivals_until(&first, seconds(75));

    assert_taken(&session.runs(command));

    let mut arrivals = session.server.arrivals_until(step, seconds(10));
    let gone = arrivals.last().unwrap().at - told[0].at;
    assert!(gone >= Duration::from_secs(5), "{gone:?}");
    arrivals.extend(session.server.arrivals_within(seconds(75)));
    let count = |step: &str| {
        said_in(&arrivals)
            .iter()
            .filter(|said| **said == step)
            .count()
    };
    assert_eq!(count(&first), 0);
    assert_eq!(count(step), 1);
}

#[test]
fn a_command_while_the_watcher_tells_a_step() {
    thread::scope(|scope| {
        for (command, step) in each_command_with_its_step() {
            scope.spawn(move || assert_told_once_after_the_step_of_the_watcher(&command, &step));
        }
    });
}

#[test]
fn a_run_while_the_watcher_tells_a_step() {
    let session = that_answers_the_steps_with(vec![
        Reply::taken_after(Duration::from_secs(5)),
        Reply::without_a_work(),
    ]);
    session.computer.keeps_pull_requests_of(W, 1);
    let _watcher = session.is_watched();
    let step = told_a_pull_request_of(W, &address_with(1));
    let told = session.server.arrivals_until(&step, seconds(75));

    assert_eq!(session.takes_work().status, Some(0));

    let arrivals = session.server.arrivals_until(ASKED_FOR_A_WORK, seconds(10));
    let gone = arrivals.last().unwrap().at - told[0].at;
    assert!(gone >= Duration::from_secs(5), "{gone:?}");
    assert!(
        !said_in(&arrivals).contains(&step.as_str()),
        "{arrivals:#?}"
    );
}

#[test]
fn a_command_and_a_run_while_the_watcher_waits_for_the_next_look() {
    let session = that_answers_the_steps_with(vec![Reply::taken(), Reply::without_a_work()]);
    let [mut watcher] = watchers_in_step(&session.computer, [W]);
    assert_eq!(
        watcher.said_until(65, &session.server),
        [(60, heartbeat_of(W))]
    );

    for (command, said) in [
        (vec!["link", W, P], told_a_pull_request_of(W, P)),
        (vec!["take"], ASKED_FOR_A_WORK.to_owned()),
    ] {
        let begins = Instant::now();
        let ran = session.starts(&command);

        let arrival = session.server.next();

        assert_eq!(arrival.said, said);
        let gone = arrival.at - begins;
        assert!(gone < Duration::from_secs(2), "{command:?}: {gone:?}");
        assert_eq!(ran.ended().status, Some(0));
    }
}

#[test]
fn a_command_and_a_run_while_the_watcher_sends_a_heartbeat() {
    let held_back = Duration::from_secs(9);
    let session = Session::that_lives_with(Replies {
        to_heartbeats: vec![Reply::taken_after(held_back)],
        to_others: vec![Reply::taken(), Reply::without_a_work()],
    });
    let _watcher = session.is_watched();
    let heartbeat = session.server.arrivals_until(&heartbeat_of(W), seconds(75));

    assert_taken(&session.links(P));
    assert_eq!(session.takes_work().status, Some(0));

    assert!(heartbeat[0].at.elapsed() < held_back);
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [&told_a_pull_request_of(W, P), ASKED_FOR_A_WORK]
    );
}
