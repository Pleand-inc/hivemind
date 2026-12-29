#![cfg(test)]

use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, within_a_pause_of};
use crate::processes::{LONGEST_WAIT, wait_until};
use crate::quick_watcher::{said_in, seconds};
use crate::server::{Reply, told_a_failed_start_of, told_a_session_of};
use crate::session::{Session, answered_with};
use crate::taking_work::records::put_a_link_to_nothing_in_the_place_of_the_records_of;
use crate::work::{ANOTHER_WORK, KEY, W};

struct Fault {
    called: &'static str,
    begins: fn(&Session),
    ends: fn(&Session),
}

fn aside(session: &Session) -> PathBuf {
    session.computer.folder().join("aside")
}

fn folder_of_the_settings(folder: &str) -> String {
    format!(r#""folder":"{folder}""#)
}

const OF_THE_COMPUTER: [Fault; 6] = [
    Fault {
        called: "no settings",
        begins: |session| fs::rename(session.computer.settings_file(), aside(session)).unwrap(),
        ends: |session| fs::rename(aside(session), session.computer.settings_file()).unwrap(),
    },
    Fault {
        called: "an unknown key",
        begins: |session| {
            session
                .computer
                .replace_in_the_settings(r#""take""#, r#""takes""#);
        },
        ends: |session| {
            session
                .computer
                .replace_in_the_settings(r#""takes""#, r#""take""#);
        },
    },
    Fault {
        called: "no folder for sessions",
        begins: |session| {
            session.computer.replace_in_the_settings(
                &folder_of_the_settings(session.agent.folder().to_str().unwrap()),
                &folder_of_the_settings("/no/such/folder"),
            );
        },
        ends: |session| {
            session.computer.replace_in_the_settings(
                &folder_of_the_settings("/no/such/folder"),
                &folder_of_the_settings(session.agent.folder().to_str().unwrap()),
            );
        },
    },
    Fault {
        called: "no key",
        begins: |session| fs::remove_file(session.computer.key_file()).unwrap(),
        ends: |session| assert!(session.computer.set_key(KEY.as_bytes()).status.success()),
    },
    Fault {
        called: "a broken record",
        begins: |session| {
            session
                .computer
                .told_the_start_of(ANOTHER_WORK, State::Started);
            fs::write(session.computer.record_file(ANOTHER_WORK), "{").unwrap();
        },
        ends: |session| {
            session
                .computer
                .told_the_start_of(ANOTHER_WORK, State::Started);
        },
    },
    Fault {
        called: "records that cannot be listed",
        begins: |session| fs::write(session.computer.folder().join("works"), "").unwrap(),
        ends: |session| fs::remove_file(session.computer.folder().join("works")).unwrap(),
    },
];

#[test]
fn a_fault_of_the_computer() {
    thread::scope(|scope| {
        for fault in OF_THE_COMPUTER {
            scope.spawn(move || {
                println!("{}", fault.called);
                let session = Session::that_waits_for_a_work();
                (fault.begins)(&session);
                session.server.gets(Reply::with_w());
                let _open = Accompanied::quickly_on(&session.computer);
                let time_of_two_rounds = seconds(50);
                let meanwhile = session.server.arrivals_within(time_of_two_rounds);
                assert_eq!(said_in(&meanwhile), [""; 0]);

                (fault.ends)(&session);

                let limit = within_a_pause_of(30).end;
                session.server.arrivals_until(&told_a_session_of(W), limit);
                assert_eq!(session.agent.works_started(), [W]);
            });
        }
    });
}

fn assert_that_w_is_started_after_a_round_that_got(reply: Reply) {
    let session = Session::of_a_server_that_goes_on_after(
        vec![reply, Reply::with_w()],
        TestAgent::that_starts_a_session(),
    );

    let mut open = Accompanied::quickly_on(&session.computer);

    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    assert!(open.has_its_companion());
    assert_eq!(session.agent.works_started(), [W]);
}

#[test]
fn a_fault_of_the_server() {
    thread::scope(|scope| {
        for reply in answered_with(&[500, 401])
            .into_iter()
            .chain([Reply::of(200, "{")])
        {
            scope.spawn(move || assert_that_w_is_started_after_a_round_that_got(reply));
        }
    });
}

#[test]
fn a_server_that_cannot_be_reached_for_a_time() {
    let session = Session::that_waits_for_a_work();
    let closed = {
        let closed = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", closed.local_addr().unwrap())
    };
    session
        .computer
        .replace_in_the_settings(&session.server.address(), &closed);
    let _open = Accompanied::quickly_on(&session.computer);
    wait_until("a round without a connection", || {
        session
            .computer
            .text_of_the_last_round()
            .contains("no answer")
    });

    session.server.gets(Reply::with_w());
    session
        .computer
        .replace_in_the_settings(&closed, &session.server.address());

    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    assert_eq!(session.agent.works_started(), [W]);
}

fn assert_that_the_second_work_is_started(first: &str, reason: &str) {
    let agent = TestAgent::that_runs(&format!(
        r#"if [ -e "$here/well" ]; then leave_a_session; else {first}; fi"#
    ));
    let session = Session::of_a_server_that_goes_on_after(vec![Reply::with_w()], agent);
    let _open = Accompanied::quickly_on(&session.computer);
    session
        .server
        .arrivals_until(&told_a_failed_start_of(W, reason), LONGEST_WAIT);

    fs::write(session.agent.folder().join("well"), "").unwrap();
    session.server.gets(Reply::with_another_work());

    session
        .server
        .arrivals_until(&told_a_session_of(ANOTHER_WORK), LONGEST_WAIT);
}

#[test]
fn a_start_that_failed() {
    thread::scope(|scope| {
        for (first, reason) in [
            ("exit 1", "agent-failed"),
            ("exec sleep 40", "outcome-unknown"),
        ] {
            scope.spawn(move || assert_that_the_second_work_is_started(first, reason));
        }
    });
}

#[test]
fn an_agent_that_does_not_exist_for_a_time() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::with_w()],
        TestAgent::that_starts_a_session(),
    );
    let program = session.agent.program();
    let aside = program.with_extension("aside");
    fs::rename(&program, &aside).unwrap();
    let _open = Accompanied::quickly_on(&session.computer);
    let failed = told_a_failed_start_of(W, "agent-not-started");
    session.server.arrivals_until(&failed, LONGEST_WAIT);

    fs::rename(aside, program).unwrap();
    session.server.gets(Reply::with_another_work());

    session
        .server
        .arrivals_until(&told_a_session_of(ANOTHER_WORK), LONGEST_WAIT);
}

#[test]
fn the_records_cannot_be_written_for_a_time() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::with_w(); 3],
        TestAgent::that_starts_a_session(),
    );
    let works = put_a_link_to_nothing_in_the_place_of_the_records_of(&session.computer);
    let mut open = Accompanied::quickly_on(&session.computer);
    session.next_question();
    session.next_question();
    assert!(open.has_its_companion());

    fs::remove_file(works).unwrap();

    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    assert_eq!(session.agent.works_started(), [W]);
}

#[test]
fn a_watcher_cannot_be_started_for_a_time() {
    let session = Session::that_waits_for_a_work();
    let process = session.agent.leaves_a_session();
    session.computer.holds_a_session_of(W, process);
    let watchers = session.computer.folder_of_the_watchers();
    fs::write(&watchers, "").unwrap();
    let mut open = Accompanied::quickly_on(&session.computer);
    session.computer.waits_for_the_end_of_the_round();
    session.computer.waits_for_a_further_round();
    let met = session.computer.text_of_the_last_round();
    assert!(met.contains("Nothing watches the session"), "{met}");
    assert!(open.has_its_companion());

    fs::remove_file(watchers).unwrap();

    wait_until("the watcher of W", || {
        !session.computer.watchers_of(W).is_empty()
    });
}
