#![cfg(test)]

use std::fs;

use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, within_a_pause_of};
use crate::computer::address_with;
use crate::processes::LONGEST_WAIT;
use crate::quick_watcher::{said_beside_heartbeats_in, said_in, seconds};
use crate::runs::settings_with;
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, told_a_pull_request_of, told_a_session_of,
};
use crate::session::Session;
use crate::work::{ANOTHER_WORK, W};

const TAKES: &str = r#""take":true"#;
const TAKES_NOT: &str = r#""take":false"#;

#[test]
fn the_taking_is_turned_off_and_on() {
    let session = Session::that_waits_for_a_work();
    let _open = Accompanied::quickly_on(&session.computer);
    session.next_question();
    session.computer.replace_in_the_settings(TAKES, TAKES_NOT);
    session.computer.kept_pull_requests_of(W, 1);
    let meanwhile = session.server.arrivals_within(seconds(60));
    assert_eq!(said_in(&meanwhile), [""; 0]);

    session.computer.replace_in_the_settings(TAKES_NOT, TAKES);

    let limit = within_a_pause_of(30).end;
    let arrivals = session.server.arrivals_until(ASKED_FOR_A_WORK, limit);
    assert_eq!(
        said_in(&arrivals),
        [
            &told_a_pull_request_of(W, &address_with(1)),
            ASKED_FOR_A_WORK
        ]
    );
}

#[test]
fn another_number_and_a_record_of_a_run() {
    let session = Session::that_waits_for_a_work();
    let _two = [(); 2].map(|()| Accompanied::quickly_on(&session.computer));
    session.next_question();
    session.next_question();
    session.computer.waits_for_the_end_of_the_round();
    session.server.gets(Reply::with_w());
    let run = session.takes_work();
    assert_eq!(run.output, format!("{W}\n"), "{}", run.errors());
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    session.server.gets(Reply::with_another_work());
    let meanwhile = session.server.arrivals_within(seconds(60));
    assert_eq!(said_beside_heartbeats_in(&meanwhile), [""; 0]);

    session.computer.allows_at_work(2);

    let limit = within_a_pause_of(30).end;
    session
        .server
        .arrivals_until(&told_a_session_of(ANOTHER_WORK), limit);
    assert_eq!(session.agent.works_started(), [W, ANOTHER_WORK]);
}

#[test]
fn another_key_server_agent_and_folder() {
    let session = Session::that_waits_for_a_work();
    let mut asked_last = Accompanied::quickly_on(&session.computer);
    session.next_question();
    let _other = Accompanied::quickly_on(&session.computer);
    let server = TestServer::that_goes_on_after(vec![Reply::with_w()]);
    let agent = TestAgent::that_starts_a_session_after("pwd -P | tell folder");
    let projects = TempDir::new().unwrap();

    let settings = settings_with(
        &server.address(),
        &[agent.program().to_str().unwrap()],
        projects.path(),
    )
    .replace(
        TAKES,
        &format!(r#"{TAKES},"sessions":[{:?}]"#, agent.program_of_the_list()),
    );
    fs::write(session.computer.settings_file(), settings).unwrap();
    assert!(session.computer.set_key(b"k-77b2").status.success());
    asked_last.session.is_killed();

    let step = told_a_session_of(W);
    let arrivals = server.arrivals_until(&step, LONGEST_WAIT);
    assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK, &step]);
    assert_eq!(agent.works_started(), [W]);
    assert_eq!(
        agent.told("folder").trim(),
        projects.path().canonicalize().unwrap().to_str().unwrap()
    );
    let found = session.computer.record_of(W).session.unwrap();
    assert_eq!(
        found.process.number.to_string(),
        agent.process_of_the_session()
    );
    for request in server.seen().requests {
        assert_eq!(request.header("authorization"), Some("Bearer k-77b2"));
    }
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    assert_eq!(session.agent.works_started(), [""; 0]);
}
