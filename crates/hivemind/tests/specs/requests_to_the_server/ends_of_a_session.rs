#![cfg(test)]

use std::time::Duration;

use super::steps::{NAMES_OF_THE_HEADERS, name_of_this_computer, names_of_the_headers_of};
use crate::processes::kill;
use crate::server::{
    ASKED_FOR_A_WORK, Replies, Reply, told_a_session_of, told_the_end_of_the_session_of,
};
use crate::session::{Session, answered_with};
use crate::work::W;

#[test]
fn a_session_that_ends_without_a_word_and_whose_work_is_given_once_more() {
    let given_and_two_steps_taken = [vec![Reply::with_w()], answered_with(&[204, 204])].concat();
    let session = Session::not_started_yet_with(vec![given_and_two_steps_taken; 2].concat());
    let (start, end) = (told_a_session_of(W), told_the_end_of_the_session_of(W));
    assert_eq!(session.takes_work().status, Some(0));

    kill(&session.agent.process_of_the_session());
    session.server.arrivals_until(&end, Duration::from_secs(40));
    let second_run = session.takes_work();

    assert_eq!(second_run.status, Some(1));
    assert_eq!(session.agent.works_started(), [W]);
    let folder = session.agent.folder().to_str().unwrap().to_owned();
    let seen = session.server.seen();
    let once = [ASKED_FOR_A_WORK, &start, &end];
    assert_eq!(seen.said(), [once, once].concat());
    let request = &seen.requests[2];
    assert_eq!(names_of_the_headers_of(request), NAMES_OF_THE_HEADERS);
    for (_, value) in &request.headers {
        for of_the_computer in ["7c5dcf5d", &folder, &name_of_this_computer()] {
            assert!(!value.contains(of_the_computer), "{value}");
        }
    }
}

#[test]
fn the_start_waits_when_the_session_ends() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: answered_with(&[500, 204, 204]),
    });
    session
        .computer
        .change_the_record_of(W, |record| record.told = false);
    let watcher = session.is_watched();

    kill(&session.agent.process_of_the_session());

    assert_eq!(watcher.ended().status, Some(0));
    assert_eq!(
        session.said(),
        [
            told_a_session_of(W),
            told_a_session_of(W),
            told_the_end_of_the_session_of(W)
        ]
    );
}
