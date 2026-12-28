#![cfg(test)]

use std::fs;
use std::net::TcpListener;
use std::thread;

use crate::computer::{Computer, address_with};
use crate::quick_watcher::{
    assert_that_from_one_heartbeat_to_the_next_go, heartbeats_in, said_in, seconds,
};
use crate::server::{Replies, Reply, TestServer, heartbeat_of, told_a_pull_request_of};
use crate::session::Session;
use crate::work::{KEY, W};

struct Fault {
    called: &'static str,
    begins: fn(&Computer),
    ends: fn(&Computer),
}

const FAULTS: [Fault; 4] = [
    Fault {
        called: "no key",
        begins: |computer| fs::remove_file(computer.key_file()).unwrap(),
        ends: |computer| assert!(computer.set_key(KEY.as_bytes()).status.success()),
    },
    Fault {
        called: "no settings",
        begins: |computer| {
            fs::rename(computer.settings_file(), computer.folder().join("aside")).unwrap();
        },
        ends: |computer| {
            fs::rename(computer.folder().join("aside"), computer.settings_file()).unwrap();
        },
    },
    Fault {
        called: "an unknown key",
        begins: |computer| computer.replace_in_the_settings(r#""take""#, r#""takes""#),
        ends: |computer| computer.replace_in_the_settings(r#""takes""#, r#""take""#),
    },
    Fault {
        called: "a broken record",
        begins: |computer| {
            fs::rename(computer.record_file(W), computer.folder().join("aside")).unwrap();
            fs::write(computer.record_file(W), "{").unwrap();
        },
        ends: |computer| {
            assert_eq!(fs::read_to_string(computer.record_file(W)).unwrap(), "{");
            fs::rename(computer.folder().join("aside"), computer.record_file(W)).unwrap();
        },
    },
];

#[test]
fn what_a_heartbeat_needs_is_missing_for_a_time() {
    thread::scope(|scope| {
        for fault in FAULTS {
            scope.spawn(move || {
                let called = fault.called;
                let session = Session::that_lives_with(Replies::default());
                let mut watcher = session.is_watched();
                thread::sleep(seconds(30));

                (fault.begins)(&session.computer);
                let meanwhile = session.server.arrivals_within(seconds(60));
                (fault.ends)(&session.computer);

                assert_eq!(said_in(&meanwhile), [""; 0], "{called}");
                let arrivals = session.server.arrivals_within(seconds(60));
                assert_eq!(said_in(&arrivals), [heartbeat_of(W)], "{called}");
                assert!(watcher.still_runs(), "{called}");
            });
        }
    });
}

#[test]
fn the_server_is_away() {
    let session = Session::that_lives_with(Replies::default());
    let address = {
        let closed = TcpListener::bind("127.0.0.1:0").unwrap();
        closed.local_addr().unwrap().to_string()
    };
    session
        .computer
        .replace_in_the_settings(&session.server.address(), &format!("http://{address}"));
    let mut watcher = session.is_watched();
    thread::sleep(seconds(130));

    let server = TestServer::at(&address);

    let mut arrivals = server.arrivals_until(&heartbeat_of(W), seconds(75));
    arrivals.extend(server.arrivals_within(seconds(80)));
    assert_eq!(said_in(&arrivals), [heartbeat_of(W), heartbeat_of(W)]);
    assert_that_from_one_heartbeat_to_the_next_go(&(seconds(60)..seconds(75)), &arrivals);
    assert!(watcher.still_runs());
}

#[test]
fn the_answer_to_a_step_cannot_be_written_down() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken(), Reply::taken()],
    });
    session.computer.keeps_pull_requests_of(W, 1);
    let mut watcher = session.is_watched();
    let folder = session.computer.cannot_write_the_record_of(W);

    let step = told_a_pull_request_of(W, &address_with(1));
    let mut arrivals = session.server.arrivals_within(seconds(85));
    fs::remove_dir(folder).unwrap();
    arrivals.extend(session.server.arrivals_within(seconds(120)));

    assert_eq!(heartbeats_in(&arrivals).len(), 3);
    assert_eq!(
        said_in(&arrivals),
        [
            &step,
            &heartbeat_of(W),
            &step,
            &heartbeat_of(W),
            &heartbeat_of(W)
        ]
    );
    assert!(watcher.still_runs());
}

#[test]
fn a_start_whose_answer_cannot_be_written_down_is_followed_by_heartbeats() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    });
    session
        .computer
        .change_the_record_of(W, |record| record.told = false);
    let _watcher = session.is_watched();
    session.computer.cannot_write_the_record_of(W);

    let arrivals = session.server.arrivals_within(seconds(85));

    assert_eq!(
        said_in(&arrivals),
        [crate::server::told_a_session_of(W), heartbeat_of(W)]
    );
}
