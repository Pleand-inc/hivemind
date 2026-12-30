#![cfg(test)]

use super::in_step::{said_in_the_next_second_of, watchers_in_step};
use super::passed_over::{HeldBack, OTHER, WATCHED, session_beside_another_that_lives};
use crate::computer::address_with;
use crate::server::{heartbeat_of, told_a_pull_request_of};
use crate::session::{answered_with, assert_taken};

const MOMENTS: usize = 40;

fn assert_told_before_the_heartbeat_of_the_other(moment: usize, said: &[String]) {
    assert_eq!(
        said,
        [
            told_a_pull_request_of(OTHER, &address_with(1)),
            heartbeat_of(OTHER)
        ],
        "{moment}"
    );
}

#[test]
fn the_heartbeats_of_two_works_are_due_at_one_moment() {
    let session = session_beside_another_that_lives(answered_with(&[500; MOMENTS]));
    session.computer.keeps_pull_requests_of(OTHER, 1);
    let mut watchers = watchers_in_step(&session.computer, [WATCHED, OTHER]);

    for moment in 1..=MOMENTS {
        let mut said: Vec<_> = (0..60)
            .flat_map(|_| said_in_the_next_second_of(&mut watchers, &session.server))
            .collect();

        said.retain(|said| *said != heartbeat_of(WATCHED));
        assert_told_before_the_heartbeat_of_the_other(moment, &said);
    }
}

#[test]
fn the_watcher_of_another_work_while_the_watcher_tries_again() {
    let commands: Vec<_> = (0..MOMENTS).map(|_| HeldBack::new()).collect();
    let session = session_beside_another_that_lives(
        commands
            .iter()
            .flat_map(|command| [command.answer(204), answered_with(&[500]).remove(0)])
            .collect(),
    );
    session.computer.keeps_pull_requests_of(OTHER, 1);
    let mut watchers = watchers_in_step(&session.computer, [WATCHED, OTHER]);

    for (due, (moment, held_back)) in (60..).step_by(60).zip((1..).zip(&commands)) {
        let [watcher, other] = &mut watchers;
        watcher.said_until(due - 1, &session.server);
        let command = session.starts(&["link", WATCHED, &address_with(moment)]);
        session.server.next();
        let said_meanwhile = watcher.said_until(due + 9, &session.server);
        held_back.is_answered();
        assert_taken(&command.ended());
        other.said_until(due - 1, &session.server);

        let said = said_in_the_next_second_of(&mut watchers, &session.server);

        assert_eq!(said_meanwhile, [(due, heartbeat_of(WATCHED))]);
        assert_told_before_the_heartbeat_of_the_other(moment, &said);
    }
}
