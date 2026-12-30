#![cfg(test)]

use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::companions::{OpenSession, hook_on};
use crate::leaving_a_session::left_with;
use crate::quick_watcher::{said_in, seconds};
use crate::requests_to_the_server::redirects::redirect;
use crate::runs::{Ran, ran_with};
use crate::server::{Reply, TestServer};
use crate::session::answered_with;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{GONE, IDLE, ListedSession, R, WORKING, listed, sign_of, within};

fn assert_that_a_minute_lies_between_the_signs_answered_with(reply: Reply) {
    let mut signs = ListedSession::new().timed();
    signs.session.server.answers_each_sign_with(reply);
    let mut said_at = Vec::new();
    for second in (0..=180).step_by(10) {
        let working = second / 20 % 2 == 1;
        signs.is_listed_with(if working { "busy" } else { "idle" });

        let said = signs.says_at(second);

        if !said.is_empty() {
            assert_eq!(said, [sign_of(S, if working { WORKING } else { IDLE })]);
            said_at.push(second);
        }
    }

    assert!(said_at.len() >= 3, "{said_at:?}");
    for pair in said_at.windows(2) {
        assert!((60..=90).contains(&(pair[1] - pair[0])), "{said_at:?}");
    }
}

#[test]
fn a_server_that_takes_no_signs() {
    let second = TestServer::with(Vec::new());
    thread::scope(|scope| {
        for reply in [
            Reply::of(404, ""),
            Reply::of(403, ""),
            Reply::of(409, ""),
            Reply::of(500, ""),
            redirect(302, &second.address()),
            Reply::silence(),
        ] {
            scope.spawn(|| assert_that_a_minute_lies_between_the_signs_answered_with(reply));
        }
        scope.spawn(|| {
            let mut signs = ListedSession::new().gets_a_quick_companion();
            let server = &signs.session.server;
            server.answers_each_sign_with(Reply::of(404, ""));

            let arrivals = server.arrivals_within(seconds(80));

            assert_eq!(said_in(&arrivals), [sign_of(S, IDLE), sign_of(S, IDLE)]);
            assert!(signs.open.has_its_companion());
        });
    });
    assert_eq!(second.seen().connections, 0);
}

#[test]
fn the_server_takes_signs_again() {
    for goes_on_with_another in [false, true] {
        let mut signs = ListedSession::answered_with(answered_with(&[500])).timed();
        assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);

        let another_window = OpenSession::new();
        let process = &signs.window.open.process;
        let (list, next) = if goes_on_with_another {
            (
                vec![
                    listed("idle", R, process),
                    listed("idle", S, &another_window.process),
                ],
                sign_of(R, IDLE),
            )
        } else {
            (vec![listed("busy", S, process)], sign_of(S, WORKING))
        };
        signs.session.agent.keeps_as_the_list(&list);

        assert_eq!(signs.says_from_to(10, 120), [(60, next)]);
    }
}

#[test]
fn the_end_comes_right_after_a_sign_that_was_not_taken() {
    let mut signs = ListedSession::answered_with(answered_with(&[500])).gets_a_quick_companion();
    let server = &signs.session.server;
    assert_eq!(server.next_arrival(), sign_of(S, IDLE));

    thread::sleep(seconds(5));
    signs.open.session.is_killed();

    let arrivals = server.arrivals_until(&sign_of(S, GONE), within(17));
    assert_eq!(arrivals.len(), 1);
}

#[test]
fn an_end_that_is_not_taken_and_another_session_in_the_window() {
    let mut signs = ListedSession::answered_with(answered_with(&[204, 500])).timed();
    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);
    let entry = listed("idle", R, &signs.window.open.process);
    signs.session.agent.keeps_as_the_list(&[entry]);

    assert_eq!(signs.says_at(10), [sign_of(S, GONE), sign_of(R, IDLE)]);
}

fn lasted_with(runs: fn(&mut Command) -> Ran, tells_signs: bool) -> Duration {
    let ListedSession { session, open } = ListedSession::new();
    session.server.answers_each_sign_with(Reply::silence());
    if !tells_signs {
        session.computer.tells_no_signs();
    }
    let ran = runs(&mut hook_on(&session.computer, &open.process));
    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    ran.lasted
}

#[test]
fn nobody_waits_for_a_sign() {
    for runs in [ran_with, left_with] {
        let [with_signs, without] = [true, false].map(|tells| lasted_with(runs, tells));

        assert!(
            with_signs.abs_diff(without) < Duration::from_secs(1),
            "{with_signs:?} {without:?}"
        );
    }
}
