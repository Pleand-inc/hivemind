#![cfg(test)]

use std::ops::Range;
use std::os::unix::process::CommandExt;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use super::certificates::Authority;
use super::redirects::redirect;
use super::steps::{NAMES_OF_THE_HEADERS, name_of_this_computer, names_of_the_headers_of};
use crate::agent::TestAgent;
use crate::processes::{is_running, sockets_of};
use crate::quick_watcher::{
    assert_that_from_one_heartbeat_to_the_next_go, heartbeats_in, quick_watcher_on, said_in,
    seconds, watching,
};
use crate::runs::{computer_of, ran_on, watcher_on};
use crate::server::{
    Replies, Reply, TestServer, Then, heartbeat_of, told_a_pull_request_of, told_a_session_of,
};
use crate::session::{P, Session, answered_with, assert_kept_for_later};
use crate::watching_a_session::passed_over::{
    HeldBack, OTHER, WATCHED, passed_over_beside, session_of_two_works,
};
use crate::work::{KEY, W};

const FROM_ONE_TO_THE_NEXT: Range<Duration> = Duration::from_secs(60)..Duration::from_secs(75);
const TIME_OF_TWO: Duration = Duration::from_secs(150);

fn that_answers_the_heartbeats_with(reply: Reply) -> Session {
    Session::that_lives_with(Replies {
        to_heartbeats: vec![reply],
        to_others: Vec::new(),
    })
}

#[test]
fn a_session_lives() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    computer.replace_in_the_settings(&server.address(), &format!("{}/hivemind", server.address()));

    let ran = ran_on(&computer);

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    let arrivals = server.arrivals_within(Duration::from_secs(150).saturating_sub(ran.lasted));
    assert_eq!(heartbeats_in(&arrivals).len(), 2, "{arrivals:#?}");
    let requests = server.seen().requests;
    assert_eq!(requests.len(), 4);
    assert!(requests[1].body.contains("session-started"));
    for request in &requests[2..] {
        assert_eq!(
            request.line,
            format!("POST /hivemind/works/{W}/heartbeats HTTP/1.1")
        );
        assert_eq!(request.body, "{}");
        assert_eq!(names_of_the_headers_of(request), NAMES_OF_THE_HEADERS);
        assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
        assert_eq!(request.header("content-type"), Some("application/json"));
        for (name, value) in &request.headers {
            for of_the_computer in [agent.folder().to_str().unwrap(), &name_of_this_computer()] {
                assert!(!value.contains(of_the_computer), "{value}");
            }
            assert!(name == "authorization" || !value.contains(KEY), "{value}");
        }
    }
}

#[test]
fn the_start_is_not_told_yet() {
    thread::scope(|scope| {
        for status in [204, 404, 409] {
            scope.spawn(move || {
                let session = Session::that_lives_with(Replies {
                    to_heartbeats: Vec::new(),
                    to_others: answered_with(&[500, status]),
                });
                session
                    .computer
                    .change_the_record_of(W, |record| record.told = false);
                let _watcher = session.is_watched();

                let arrivals = session.server.arrivals_within(seconds(205));

                assert_eq!(
                    said_in(&arrivals),
                    [
                        told_a_session_of(W),
                        told_a_session_of(W),
                        heartbeat_of(W),
                        heartbeat_of(W)
                    ],
                    "{status}"
                );
            });
        }
    });
}

#[test]
fn answers_of_every_kind() {
    let of_another_form = r#"{"work":null,"stop":true,"heldForSeconds":0}"#;
    thread::scope(|scope| {
        for reply in [
            Reply::of(200, "no JSON"),
            Reply::of(200, of_another_form),
            Reply::of(404, ""),
            Reply::of(409, ""),
            Reply::of(401, ""),
            Reply::of(500, ""),
            Reply::closed(),
            Reply::silence(),
        ] {
            scope.spawn(move || {
                let session = that_answers_the_heartbeats_with(reply);
                let _watcher = watching(
                    &session.computer,
                    watcher_on(&session.computer, W).process_group(0),
                );

                let arrivals = session.server.arrivals_within(TIME_OF_TWO);

                assert_eq!(said_in(&arrivals), [heartbeat_of(W), heartbeat_of(W)]);
                assert_that_from_one_heartbeat_to_the_next_go(&FROM_ONE_TO_THE_NEXT, &arrivals);
                assert!(is_running(&session.agent.process_of_the_session()));
            });
        }
    });
}

#[test]
fn no_answer_and_a_slash_at_the_end_of_the_address() {
    let (closed, closings) = channel();
    let session = that_answers_the_heartbeats_with(Reply {
        at_once: Vec::new(),
        then: Then::SayWhenTheClientCloses(closed),
    });
    let address = session.server.address();
    session
        .computer
        .replace_in_the_settings(&address, &format!("{address}/hivemind/"));
    let _watcher = session.is_watched();

    let arrivals = session.server.arrivals_until(
        &format!("POST /hivemind/works/{W}/heartbeats {{}}"),
        seconds(75),
    );

    let closing = closings.recv_timeout(Duration::from_secs(12)).unwrap();
    let gone = closing - arrivals[0].at;
    let limits = Duration::from_millis(9_900)..Duration::from_secs(12);
    assert!(limits.contains(&gone), "{gone:?}");
}

#[test]
fn a_watcher_that_waits_for_the_answer_to_a_heartbeat_does_not_listen() {
    let session = that_answers_the_heartbeats_with(Reply::silence());
    let watcher = session.is_watched();
    session.server.arrivals_until(&heartbeat_of(W), seconds(75));

    let sockets = sockets_of(watcher.process());

    assert!(sockets.contains("ESTABLISHED"), "{sockets}");
    assert!(!sockets.contains("LISTEN"), "{sockets}");
}

#[test]
fn a_heartbeat_passes_over_a_proxy() {
    let second = TestServer::with(Vec::new());
    let session = Session::that_lives_with(Replies::default());

    let _watcher = watching(
        &session.computer,
        quick_watcher_on(&session.computer).env("ALL_PROXY", second.address()),
    );

    session.server.arrivals_until(&heartbeat_of(W), seconds(75));
    assert_eq!(second.seen().connections, 0);
}

#[test]
fn a_heartbeat_follows_no_redirect() {
    let second = TestServer::with(Vec::new());
    let address = format!("{}/works/{W}/heartbeats", second.address());
    let session = that_answers_the_heartbeats_with(redirect(302, &address));

    let _watcher = session.is_watched();

    let arrivals = session.server.arrivals_within(seconds(85));
    assert_eq!(said_in(&arrivals), [heartbeat_of(W)]);
    assert_eq!(second.seen().connections, 0);
}

#[test]
fn a_heartbeat_to_a_server_whose_certificate_the_system_does_not_trust() {
    let server = Authority::new().server_for("localhost");
    let session = Session::that_lives_with(Replies::default());
    session
        .computer
        .replace_in_the_settings(&session.server.address(), &server.address_over_tls());

    let mut watcher = session.is_watched();
    thread::sleep(seconds(85));

    assert!(watcher.still_runs());
    let seen = server.seen();
    assert_eq!(seen.connections, 1);
    assert_eq!(seen.requests.len(), 0);
}

#[test]
fn the_server_fails_at_a_step_and_no_run_follows() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: answered_with(&[500, 204]),
    });
    let _watcher = session.is_watched();
    let step = told_a_pull_request_of(W, P);

    assert_kept_for_later(&session.links(P));

    session.server.arrivals_until(&step, seconds(10));
    session.server.arrivals_until(&step, seconds(75));
    let later = session.server.arrivals_within(seconds(80));
    assert_eq!(said_in(&later), [heartbeat_of(W), heartbeat_of(W)]);
}

#[test]
fn the_server_fails_and_a_step_of_another_work_is_told_at_the_next_heartbeat() {
    let held_back = HeldBack::new();
    let session = session_of_two_works(vec![
        Reply::of(500, ""),
        held_back.answer(204),
        Reply::taken(),
    ]);
    let step = told_a_pull_request_of(WATCHED, P);
    assert_kept_for_later(&session.runs(&["link", WATCHED, P]));
    assert_eq!(session.server.next_arrival(), step);

    let mut passed = passed_over_beside(&["complete", OTHER], &held_back, &session);

    assert_eq!(passed.said_meanwhile, [(60, heartbeat_of(WATCHED))]);
    assert_eq!(
        passed.watcher.said_until(180, &session.server),
        [
            (69, step),
            (120, heartbeat_of(WATCHED)),
            (180, heartbeat_of(WATCHED))
        ]
    );
}
