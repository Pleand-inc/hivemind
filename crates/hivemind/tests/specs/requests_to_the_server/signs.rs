#![cfg(test)]

use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use super::certificates::Authority;
use super::redirects::redirect;
use super::waiting::{ServerThatTakesNoConnection, head_without_a_body};
use crate::companions::{ROOM_OF_A_BUSY_COMPUTER, quick_companion_on, within_a_pause_of};
use crate::quick_watcher::seconds;
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, Then};
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{
    ASKING, GONE, IDLE, ListedSession, TimedSigns, UNKNOWN, WORKING, sign_of,
};
use crate::work::KEY;

fn at_an_address_with_a_path(replies: Vec<Reply>, end: &str) -> TimedSigns {
    let listed = ListedSession::answered_with(replies);
    let address = listed.session.server.address();
    listed
        .session
        .computer
        .replace_in_the_settings(&address, &format!("{address}{end}"));
    listed.timed()
}

fn sign_at_the_path(body: &str) -> String {
    sign_of(S, body).replace("PATCH ", "PATCH /hivemind")
}

#[test]
fn a_session_begins_and_works() {
    let mut signs = at_an_address_with_a_path(Vec::new(), "/hivemind");

    for (second, status, body) in [
        (0, "idle", IDLE),
        (10, "busy", WORKING),
        (20, "waiting", ASKING),
        (30, "resting", UNKNOWN),
    ] {
        signs.is_listed_with(status);
        assert_eq!(signs.says_at(second), [sign_at_the_path(body)]);
    }
    signs.window.open.is_killed();
    assert_eq!(
        signs.says_when_it_is_found_ended_at(40),
        [sign_at_the_path(GONE)]
    );

    let requests = signs.session.server.seen().requests;
    assert_eq!(requests.len(), 5);
    for request in requests {
        assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
        assert_eq!(
            request.header("content-type"),
            Some("application/merge-patch+json")
        );
        for (name, value) in &request.headers {
            assert!(name == "authorization" || !value.contains(KEY), "{value}");
        }
    }
}

#[test]
fn each_status() {
    let second = TestServer::with(Vec::new());
    for (reply, next) in [
        (Reply::of(200, "no JSON"), 300),
        (Reply::of(204, r#"{"state":"gone","stop":true}"#), 300),
        (redirect(302, &second.address()), 60),
        (Reply::of(400, ""), 60),
        (Reply::of(401, ""), 60),
        (Reply::of(403, ""), 60),
        (Reply::of(404, ""), 60),
        (Reply::of(409, ""), 60),
        (Reply::of(429, ""), 60),
        (Reply::of(500, ""), 60),
        (Reply::of(503, ""), 60),
        (Reply::closed(), 60),
    ] {
        let status = String::from_utf8_lossy(&reply.at_once).into_owned();
        let mut signs = ListedSession::answered_with(vec![reply]).timed();

        let said = signs.says_from_to(0, 350);

        assert_eq!(
            said[..2],
            [(0, sign_of(S, IDLE)), (next, sign_of(S, IDLE))],
            "{status}"
        );
    }
}

#[test]
fn a_pause_that_is_named_to_a_sign_request() {
    let listed = ListedSession::new();
    let computer = &listed.session.computer;
    computer.replace_in_the_settings(r#""take":false"#, r#""take":true"#);
    listed
        .session
        .server
        .answers_each_sign_with(Reply::with_retry_after("600", 503, ""));
    let signs = listed.gets_a_quick_companion();

    let arrivals = signs.session.server.arrivals_within(seconds(85));

    let sign = sign_of(S, IDLE);
    for (said, pause) in [(ASKED_FOR_A_WORK, 30), (sign.as_str(), 60)] {
        let at: Vec<_> = arrivals
            .iter()
            .filter(|arrival| arrival.said == said)
            .map(|arrival| arrival.at)
            .collect();
        let gone = at[1] - at[0];
        assert!(within_a_pause_of(pause).contains(&gone), "{said}: {gone:?}");
    }
}

#[test]
fn a_sign_request_on_the_way_to_the_server() {
    let second = TestServer::with(Vec::new());
    let past_a_proxy = ListedSession::new();
    let redirected = ListedSession::new();
    let address = format!("{}/sessions/{S}", second.address());
    redirected
        .session
        .server
        .answers_each_sign_with(redirect(307, &address));
    let not_trusted = Authority::new().server_for("localhost");
    let of_the_not_trusted = ListedSession::new();
    of_the_not_trusted.session.computer.replace_in_the_settings(
        &of_the_not_trusted.session.server.address(),
        &not_trusted.address_over_tls(),
    );

    let through_the_proxy = {
        let ListedSession { session, open } = past_a_proxy;
        let mut companion = quick_companion_on(&session.computer, &open.process);
        let open = open.accompanied_by(companion.env("ALL_PROXY", second.address()));
        (session, open)
    };
    let redirected = redirected.gets_a_quick_companion();
    let _not_trusted = of_the_not_trusted.gets_a_quick_companion();
    thread::sleep(seconds(50));

    for server in [&through_the_proxy.0.server, &redirected.session.server] {
        assert_eq!(server.arrivals_since_the_last_look(), [sign_of(S, IDLE)]);
    }
    assert_eq!(second.seen().connections, 0);
    let seen = not_trusted.seen();
    assert_eq!(seen.connections, 1);
    assert_eq!(seen.requests.len(), 0);
}

fn assert_given_up_after_10_seconds(gone: Duration) {
    let limits = Duration::from_millis(9_900)..Duration::from_secs(12);
    assert!(limits.contains(&gone), "{gone:?}");
}

#[test]
fn an_answer_that_does_not_come() {
    thread::scope(|scope| {
        scope.spawn(|| {
            let (closed, closings) = channel();
            let mut signs = ListedSession::answered_with(vec![Reply {
                at_once: Vec::new(),
                then: Then::SayWhenTheClientCloses(closed),
            }])
            .timed();
            signs.window.is_looked_at(0);

            let began = signs.session.server.next().at;
            assert_given_up_after_10_seconds(closings.recv().unwrap() - began);
        });
        scope.spawn(|| {
            let server = ServerThatTakesNoConnection::new();
            let listed = ListedSession::new();
            listed
                .session
                .computer
                .replace_in_the_settings(&listed.session.server.address(), &server.address);
            let mut signs = listed.timed();
            let began = Instant::now();
            signs.window.is_looked_at(0);

            assert_given_up_after_10_seconds(began.elapsed());
        });
        scope.spawn(|| {
            let mut signs = at_an_address_with_a_path(vec![head_without_a_body()], "/hivemind/");
            let began = Instant::now();

            assert_eq!(signs.says_at(0), [sign_at_the_path(IDLE)]);

            assert!(began.elapsed() < ROOM_OF_A_BUSY_COMPUTER);
            assert_eq!(signs.says_from_to(10, 290), []);
        });
    });
}
