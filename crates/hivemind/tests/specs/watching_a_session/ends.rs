#![cfg(test)]

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use hivemind::record::State;
use hivemind::requests::SessionStep;

use crate::computer::address_with;
use crate::processes::kill;
use crate::quick_watcher::{said_in, seconds};
use crate::server::{
    ASKED_FOR_A_WORK, Replies, Reply, Then, answer, told_a_pull_request_of, told_as_completed,
    told_as_failed, told_the_end_of_the_session_of,
};
use crate::session::{P, Session, answered_with, assert_kept_for_later, assert_taken};
use crate::work::{ANOTHER_WORK, ANSWER_WITHOUT_A_WORK, W};

fn that_answers_the_steps_with(replies: Vec<Reply>) -> Session {
    Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: replies,
    })
}

fn end_the_process_of(session: &Session) {
    kill(&session.agent.process_of_the_session());
}

#[test]
fn the_end_was_told_before() {
    let session = that_answers_the_steps_with(Vec::new());
    session.computer.change_the_record_of(W, |record| {
        record.steps.keep(&SessionStep::SessionEnded);
        record.steps.count_the_first_that_waits_as_told();
    });
    end_the_process_of(&session);

    let watcher = session.is_watched().ended();

    assert_eq!(watcher.status, Some(0));
    assert!(watcher.lasted < seconds(40), "{:?}", watcher.lasted);
    assert_eq!(session.said(), [""; 0]);
}

#[test]
fn a_step_waits_at_the_end() {
    let session = that_answers_the_steps_with(answered_with(&[204, 204]));
    session.computer.keeps_pull_requests_of(W, 1);
    let watcher = session.is_watched();

    end_the_process_of(&session);

    assert_eq!(watcher.ended().status, Some(0));
    assert_eq!(
        session.said(),
        [
            told_a_pull_request_of(W, &address_with(1)),
            told_the_end_of_the_session_of(W)
        ]
    );
}

#[test]
fn a_session_that_told_its_end() {
    thread::scope(|scope| {
        for (command, step) in [
            ("complete", told_as_completed(W)),
            ("fail", told_as_failed(W)),
        ] {
            for statuses in [vec![204], vec![500, 204]] {
                let step = step.clone();
                scope.spawn(move || {
                    let session = that_answers_the_steps_with(answered_with(&statuses));
                    let watcher = session.is_watched();
                    let ran = session.ends_with(command);
                    assert_eq!(ran.status == Some(0), statuses.len() == 1);

                    end_the_process_of(&session);
                    let gone = Instant::now();

                    assert_eq!(watcher.ended().status, Some(0));
                    assert!(gone.elapsed() < seconds(60), "{:?}", gone.elapsed());
                    assert_eq!(session.said(), vec![step; statuses.len()]);
                });
            }
        }
    });
}

#[test]
fn the_session_tells_its_end_while_its_process_ends() {
    let session = that_answers_the_steps_with(vec![Reply::taken_after(seconds(9)); 5]);
    session.computer.keeps_pull_requests_of(W, 3);
    let watcher = session.is_watched();
    end_the_process_of(&session);
    thread::sleep(seconds(15));

    assert_taken(&session.ends_with("complete"));

    assert_eq!(watcher.ended().status, Some(0));
    assert_eq!(
        session.said(),
        [
            told_a_pull_request_of(W, &address_with(1)),
            told_a_pull_request_of(W, &address_with(2)),
            told_a_pull_request_of(W, &address_with(3)),
            told_as_completed(W)
        ]
    );
}

#[test]
fn steps_before_and_after_the_end_of_the_session() {
    let session = that_answers_the_steps_with(
        [vec![Reply::closed()], answered_with(&[204, 204, 204, 204])].concat(),
    );
    let _watcher = session.is_watched();
    assert_kept_for_later(&session.links(P));
    end_the_process_of(&session);
    let end = told_the_end_of_the_session_of(W);
    session.server.arrivals_until(&end, seconds(40));

    let another = address_with(9);
    assert_taken(&session.links(&another));
    assert_taken(&session.ends_with("complete"));

    assert_eq!(
        session.said(),
        [
            told_a_pull_request_of(W, P),
            told_a_pull_request_of(W, P),
            end,
            told_a_pull_request_of(W, &another),
            told_as_completed(W)
        ]
    );
}

#[test]
fn the_server_is_away_at_the_end() {
    let end = told_the_end_of_the_session_of(W);
    let session = that_answers_the_steps_with(
        [
            answered_with(&[500; 5]),
            vec![Reply::taken(), Reply::without_a_work()],
        ]
        .concat(),
    );
    let watcher = session.is_watched();

    end_the_process_of(&session);

    let watcher = watcher.ended();
    assert_eq!(watcher.status, Some(0));
    assert!(watcher.lasted < seconds(120), "{:?}", watcher.lasted);
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        vec![end.clone(); 5]
    );
    assert_eq!(session.takes_work().status, Some(0));
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [&end, ASKED_FOR_A_WORK]
    );
}

#[test]
fn the_server_comes_back() {
    let session = that_answers_the_steps_with(answered_with(&[500, 500, 204]));
    let watcher = session.is_watched();

    end_the_process_of(&session);

    let end = told_the_end_of_the_session_of(W);
    for _ in 0..3 {
        session.server.arrivals_until(&end, seconds(40));
    }
    let third = Instant::now();
    assert_eq!(watcher.ended().status, Some(0));
    assert!(third.elapsed() < seconds(20), "{:?}", third.elapsed());
    assert_eq!(session.said(), vec![end; 3]);
}

#[test]
fn a_run_is_at_work_when_the_session_ends() {
    let held_back = seconds(38);
    let at_work = 2 * held_back;
    let session = that_answers_the_steps_with(vec![
        Reply::taken_after(held_back),
        Reply {
            at_once: Vec::new(),
            then: Then::After(held_back, answer(200, ANSWER_WITHOUT_A_WORK)),
        },
        Reply::taken(),
    ]);
    session
        .computer
        .told_the_start_of(ANOTHER_WORK, State::Started);
    session.computer.keeps_pull_requests_of(ANOTHER_WORK, 1);
    let watcher = session.is_watched();
    let run = session.starts_to_take_work();
    let step_of_another_work = told_a_pull_request_of(ANOTHER_WORK, &address_with(1));
    let first = session
        .server
        .arrivals_until(&step_of_another_work, seconds(50));

    end_the_process_of(&session);

    assert_eq!(run.ended().status, Some(0));
    assert_eq!(watcher.ended().status, Some(0));
    let end = told_the_end_of_the_session_of(W);
    let arrivals = session.server.arrivals_within(Duration::ZERO);
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK, &end]);
    let gone = arrivals[1].at - first[0].at;
    let limits = at_work..at_work + Duration::from_secs(5);
    assert!(limits.contains(&gone), "{gone:?}");
}

#[test]
fn the_end_cannot_be_kept() {
    let session = that_answers_the_steps_with(vec![Reply::without_a_work(), Reply::taken()]);
    let watcher = session.is_watched();
    let folder = session.computer.cannot_write_the_record_of(W);

    end_the_process_of(&session);

    let watcher = watcher.ended();
    assert_eq!(watcher.status, Some(0));
    let limits = seconds(60)..seconds(120);
    assert!(limits.contains(&watcher.lasted), "{:?}", watcher.lasted);
    fs::remove_dir(folder).unwrap();
    assert_eq!(session.takes_work().status, Some(0));
    let end = told_the_end_of_the_session_of(W);
    let arrivals = session.server.arrivals_until(&end, Duration::from_secs(40));
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK, &end]);
}

#[test]
fn a_command_while_the_watcher_asks_for_the_list() {
    let session = that_answers_the_steps_with(answered_with(&[204]));
    session
        .agent
        .lists_with("echo yes | tell began\nsleep 9\necho yes | tell ended\nprintf '[]'");
    let _watcher = session.is_watched();
    end_the_process_of(&session);
    session.agent.told("began");

    assert_taken(&session.links(P));

    assert!(!session.agent.has_told("ended"));
}
