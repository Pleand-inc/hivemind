#![cfg(test)]

use std::fs;
use std::thread;

use tempfile::TempDir;

use crate::agent::LIST_THE_SESSIONS;
use crate::computer::address_with;
use crate::processes::kill;
use crate::quick_watcher::{heartbeats_in, said_in, seconds};
use crate::server::{Replies, Reply, TestServer, heartbeat_of, told_a_pull_request_of};
use crate::session::Session;
use crate::work::W;

#[test]
fn the_settings_and_the_key_change() {
    let session = Session::that_lives_with(Replies::default());
    let second = TestServer::with(vec![Reply::taken()]);
    let projects = TempDir::new().unwrap();
    let folder = |folder: &str| format!(r#""folder":"{folder}""#);
    session.computer.replace_in_the_settings(
        &folder(session.agent.folder().to_str().unwrap()),
        &folder(projects.path().to_str().unwrap()),
    );
    session.computer.keeps_pull_requests_of(W, 1);
    let _watcher = session.is_watched();

    assert_eq!(session.computer.set_key(b"k-77b2").status.code(), Some(0));
    session
        .computer
        .replace_in_the_settings(&session.server.address(), &second.address());
    session
        .computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    projects.close().unwrap();

    let step = told_a_pull_request_of(W, &address_with(1));
    let arrivals = second.arrivals_until(&heartbeat_of(W), seconds(75));
    assert_eq!(said_in(&arrivals), [step, heartbeat_of(W)]);
    for request in second.seen().requests {
        assert_eq!(request.header("authorization"), Some("Bearer k-77b2"));
    }
    assert_eq!(session.server.seen().connections, 0);
}

#[test]
fn the_settings_and_the_key_change_between_two_steps() {
    let held_back = seconds(30);
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken_after(held_back)],
    });
    let second = TestServer::with(vec![Reply::taken()]);
    session.computer.keeps_pull_requests_of(W, 2);
    let _watcher = session.is_watched();
    let first_step = told_a_pull_request_of(W, &address_with(1));
    session.server.arrivals_until(&first_step, seconds(75));

    assert_eq!(session.computer.set_key(b"k-77b2").status.code(), Some(0));
    session
        .computer
        .replace_in_the_settings(&session.server.address(), &second.address());

    let arrivals = second.arrivals_until(&heartbeat_of(W), seconds(50));
    assert_eq!(
        said_in(&arrivals),
        [told_a_pull_request_of(W, &address_with(2)), heartbeat_of(W)]
    );
    for request in second.seen().requests {
        assert_eq!(request.header("authorization"), Some("Bearer k-77b2"));
    }
}

#[test]
fn the_settings_name_another_program_for_the_list() {
    let session = Session::that_lives_with(Replies::default());
    let another = session.agent.folder().join("another-list");
    session.agent.write(&another, LIST_THE_SESSIONS);
    session.agent.lists_with("printf '[]'");
    let _watcher = session.is_watched();
    session.computer.replace_in_the_settings(
        session.agent.program_of_the_list().to_str().unwrap(),
        another.to_str().unwrap(),
    );

    kill(&session.agent.process_of_the_session());
    session.agent.leaves_a_session();

    let arrivals = session.server.arrivals_within(seconds(150));
    assert!(arrivals.len() >= 2, "{arrivals:#?}");
    assert_eq!(heartbeats_in(&arrivals).len(), arrivals.len());
}

#[test]
fn the_process_is_replaced_while_the_settings_cannot_be_used() {
    let session = Session::that_lives_with(Replies::default());
    let another = session.agent.folder().join("another-list");
    session.agent.write(&another, LIST_THE_SESSIONS);
    session.agent.lists_with("printf '[]'");
    let _watcher = session.is_watched();
    session.computer.replace_in_the_settings(
        session.agent.program_of_the_list().to_str().unwrap(),
        another.to_str().unwrap(),
    );
    thread::sleep(seconds(15));
    let settings = session.computer.settings_file();
    let aside = settings.with_extension("aside");

    fs::rename(&settings, &aside).unwrap();
    kill(&session.agent.process_of_the_session());
    session.agent.leaves_a_session();
    thread::sleep(seconds(60));
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    fs::rename(&aside, &settings).unwrap();

    let arrivals = session.server.arrivals_within(seconds(75));
    assert_eq!(said_in(&arrivals), [heartbeat_of(W)]);
}
