#![cfg(test)]

use std::thread;
use std::time::{Duration, Instant};

use super::certificates::Authority;
use super::redirects::redirect;
use super::waiting::{assert_given_up_after_10_seconds, head_without_a_body, slowly};
use crate::agent::TestAgent;
use crate::companions::{Accompanied, within_a_pause_of};
use crate::processes::LONGEST_WAIT;
use crate::runs::{computer_of, ran_with, run_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, Then, answer};
use crate::session::Session;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, EACH_THAT_WRITES, EMPTY_LIST, NAME, NOTE, NOTE_WITH_A_BRANCH, RELEASE,
    RELEASE_WITH_NEXT, S, START, SessionOnTheRecord, assert_done, command_in_the_session,
    computer_of_the_record_at, given_back, line_of_a_failure, patched, put,
};
use crate::work::KEY;

const LONGER_THAN_EACH_PAUSE_AFTER_A_FAILED_STEP: Duration = Duration::from_secs(75);

fn each_way_of_asking() -> [Vec<String>; 2] {
    [START.words(), vec!["list".to_owned()]]
}

fn each_method() -> [Vec<String>; 4] {
    let [start, list] = each_way_of_asking();
    [start, COMPLETE.words(), RELEASE.words(), list]
}

fn paths(session: SessionOnTheRecord) -> Vec<String> {
    session
        .seen()
        .requests
        .into_iter()
        .map(|request| request.line)
        .collect()
}

#[test]
fn no_answer() {
    thread::scope(|scope| {
        for reply in [Reply::closed(), Reply::silence(), Reply::of(500, "")] {
            scope.spawn(|| {
                let agent = TestAgent::that_starts_a_session();
                let server = TestServer::with(vec![reply, NOTE.done(), Reply::without_a_work()]);
                let session = SessionOnTheRecord {
                    computer: computer_of(&server, &agent),
                    server,
                };
                line_of_a_failure(&session.runs(START.words()));
                assert_done(&session.runs(NOTE.words()));
                let run = ran_with(&mut run_on(&session.computer));
                assert_eq!(run.status, Some(0), "{}", run.errors());
                thread::sleep(LONGER_THAN_EACH_PAUSE_AFTER_A_FAILED_STEP);

                let said = session.said();

                assert_eq!(
                    said,
                    [
                        put(r#"{"state":"held","what":"Move the button to the left"}"#),
                        patched(r#"{"progress":"Half of it"}"#),
                        ASKED_FOR_A_WORK.to_owned()
                    ]
                );
            });
        }
    });
}

#[test]
fn no_answer_to_the_second_request() {
    thread::scope(|scope| {
        for reply in [Reply::closed(), Reply::of(500, "")] {
            scope.spawn(|| {
                let session = SessionOnTheRecord::with(vec![RELEASE_WITH_NEXT.done(), reply]);

                line_of_a_failure(&session.runs(RELEASE_WITH_NEXT.words()));
                thread::sleep(LONGER_THAN_EACH_PAUSE_AFTER_A_FAILED_STEP);

                assert_eq!(
                    session.said(),
                    [patched(r#"{"next":"Look at the phone"}"#), given_back()]
                );
            });
        }
    });
}

#[test]
fn an_answer_that_does_not_come() {
    const HEAD: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n";
    thread::scope(|scope| {
        for reply in [
            Reply::silence(),
            head_without_a_body(),
            slowly(HEAD, vec![b' '; 100]),
        ] {
            for words in each_way_of_asking() {
                let session = SessionOnTheRecord::with(vec![reply.clone()]);
                scope.spawn(move || {
                    let ran = session.runs(words);

                    line_of_a_failure(&ran);
                    assert_given_up_after_10_seconds(&ran);
                });
            }
        }
    });
}

#[test]
fn an_answer_to_the_second_request_that_does_not_come() {
    let pause = Duration::from_secs(8);
    let done = NOTE.answer_with("");
    let session = SessionOnTheRecord::with(vec![
        Reply {
            at_once: Vec::new(),
            then: Then::After(pause, answer(200, &done)),
        },
        Reply::silence(),
    ]);

    let ran = session.runs(NOTE_WITH_A_BRANCH.words());

    let line = line_of_a_failure(&ran);
    assert!(line.contains("within 10 seconds"), "{line}");
    let limits = pause + Duration::from_millis(9_900)..pause + Duration::from_secs(12);
    assert!(limits.contains(&ran.lasted), "{:?}", ran.lasted);
}

#[test]
fn the_key() {
    let session = SessionOnTheRecord::with(EACH_THAT_WRITES.map(Act::done).into());
    for act in EACH_THAT_WRITES {
        assert_done(&session.runs(act.words()));
    }

    let requests = session.seen().requests;

    assert_eq!(requests.len(), EACH_THAT_WRITES.len());
    for request in requests {
        assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
        let kind = match request.line.split_once(' ').unwrap().0 {
            "PUT" => Some("application/json"),
            "PATCH" => Some("application/merge-patch+json"),
            "DELETE" => None,
            _ => panic!("{request:?}"),
        };
        assert_eq!(request.header("content-type"), kind);
        assert_eq!(request.body.is_empty(), kind.is_none());
        assert!(!request.line.contains(KEY));
        assert!(!request.body.contains(KEY));
        let holding_the_key = request
            .headers
            .iter()
            .filter(|(_, value)| value.contains(KEY));
        assert_eq!(holding_the_key.count(), 1);
    }
}

#[test]
fn a_proxy() {
    let second = TestServer::with(Vec::new());
    let session = SessionOnTheRecord::with(vec![
        START.done(),
        COMPLETE.done(),
        RELEASE.done(),
        Reply::of(200, EMPTY_LIST),
    ]);
    for words in each_method() {
        let mut command = session.command(words);
        command.env("ALL_PROXY", second.address());

        assert_done(&ran_with(&mut command));
    }

    assert_eq!(second.seen().connections, 0);
}

#[test]
fn a_redirect() {
    let second = TestServer::with(Vec::new());
    let address = format!("{}/works", second.address());
    let session = SessionOnTheRecord::with(vec![redirect(307, &address); 4]);
    for words in each_method() {
        let line = line_of_a_failure(&session.runs(words));

        assert!(line.contains("307"), "{line}");
    }

    assert_eq!(second.seen().connections, 0);
}

#[test]
fn a_certificate_that_the_system_does_not_trust() {
    let server = Authority::new().server_for("localhost");
    let computer = computer_of_the_record_at(&server.address_over_tls());
    for words in each_method() {
        let line = line_of_a_failure(&ran_with(&mut command_in_the_session(S, &computer, words)));

        assert!(line.contains("certificate"), "{line}");
    }

    let seen = server.seen();
    assert_eq!(seen.connections, 4);
    assert_eq!(seen.requests.len(), 0);
}

#[test]
fn two_addresses_of_the_server() {
    for (end, before) in [("", ""), ("/hivemind/", "/hivemind")] {
        let session = SessionOnTheRecord::with(vec![START.done(), Reply::of(200, EMPTY_LIST)]);
        let address = session.server.address();
        session
            .computer
            .replace_in_the_settings(&address, &format!("{address}{end}"));
        for words in each_way_of_asking() {
            assert_done(&session.runs(words));
        }

        assert_eq!(
            paths(session),
            [
                format!("PUT {before}/works/{NAME}?session={S} HTTP/1.1"),
                format!("GET {before}/works?session={S} HTTP/1.1"),
            ]
        );
    }
}

#[test]
fn a_pause_that_is_named_to_a_session() {
    let after_ten_minutes = |body: &str| Reply::with_retry_after("600", 200, body);
    let session = Session::of_a_server_that_goes_on_after(
        vec![
            Reply::without_a_work(),
            after_ten_minutes(&CLAIM.answer_with("")),
            CLAIM.done(),
        ],
        TestAgent::that_starts_a_session(),
    );
    session
        .server
        .answers_each_list_with(after_ten_minutes(EMPTY_LIST));
    let _open = Accompanied::quickly_on(&session.computer);
    let round = session.next_question();
    session.computer.waits_for_the_end_of_the_round();

    for words in [CLAIM.words(), vec!["list".to_owned()], CLAIM.words()] {
        let begun = Instant::now();
        assert_done(&ran_with(&mut command_in_the_session(
            S,
            &session.computer,
            words,
        )));
        assert!(session.server.next().at - begun < Duration::from_secs(2));
    }

    let next = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    let gone = next[0].at - round.at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
}
