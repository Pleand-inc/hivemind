#![cfg(test)]

use std::fs;

use hivemind::list_of_sessions::Session;
use hivemind::process::Process;
use hivemind::record::State;

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::runs::{computer_of, ran_on, ran_with};
use crate::server::{Reply, TestServer};
use crate::session_on_the_record::{
    CLAIM, COMMANDS, EACH_THAT_WRITES, EMPTY_LIST, S, SessionOnTheRecord, VARIABLE_OF_THE_SESSION,
    assert_done, assert_holds_each, command_in_no_session, command_in_the_session, done_each,
    line_of_a_failure, words_of_each_command,
};
use crate::work::{ANOTHER_WORK, W};

const PRINTED: &str = "7c5dcf5d";
const SESSION_OF_W: &str = "7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55";

fn holds_the_id(computer: &Computer, work: &str, id: &str) {
    computer.told_the_start_of(work, State::Started);
    computer.change_the_record_of(work, |record| {
        record.session = Some(Session {
            id: id.to_owned(),
            process: Process {
                number: 1,
                began: 1,
                boot: None,
            },
        });
    });
}

fn answered_for(session: &str) -> SessionOnTheRecord {
    SessionOnTheRecord::with(vec![CLAIM.done_for("move-the-button", session)])
}

fn session_of_the_claim(record: &SessionOnTheRecord, session: &str) {
    assert_done(&record.runs_in(session, CLAIM.words()));
}

fn body_of_a_claim(session: &str) -> String {
    format!(r#"{{"session":"{session}"}}"#)
}

#[test]
fn the_session_of_a_person() {
    let session = SessionOnTheRecord::with(done_each());
    for words in words_of_each_command() {
        assert_done(&session.runs(words));
    }

    let said = session.said();

    assert_eq!(said.len(), COMMANDS);
    for said in said {
        assert!(said.contains(S), "{said}");
    }
}

#[test]
fn no_session() {
    let without_hyphens = S.replace('-', "");
    let in_upper_case = S.to_uppercase();
    let no_sessions = [
        None,
        Some(""),
        Some("../f06b9564"),
        Some(in_upper_case.as_str()),
        Some(without_hyphens.as_str()),
    ];
    let session = SessionOnTheRecord::with(vec![Reply::of(200, EMPTY_LIST); no_sessions.len()]);
    for no_session in no_sessions {
        let ran = |words: Vec<String>| {
            let mut command = command_in_no_session(&session.computer, words);
            if let Some(value) = no_session {
                command.env(VARIABLE_OF_THE_SESSION, value);
            }
            ran_with(&mut command)
        };
        for act in EACH_THAT_WRITES {
            let line = line_of_a_failure(&ran(act.words()));

            assert_holds_each(&line, &["runs in no session of Claude Code"]);
        }

        assert_done(&ran(vec!["list".to_owned()]));
    }

    assert_eq!(session.said(), vec!["GET /works "; no_sessions.len()]);
}

#[test]
fn the_session_of_a_work() {
    let done = EACH_THAT_WRITES.map(|act| act.done_for("paint-the-door", W));
    let server = TestServer::with(
        [
            vec![Reply::with_w(), Reply::taken()],
            done.to_vec(),
            vec![Reply::of(200, EMPTY_LIST)],
        ]
        .concat(),
    );
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(0));
    assert_eq!(computer.record_of(W).session.unwrap().id, PRINTED);
    let runs =
        |words: Vec<String>| ran_with(&mut command_in_the_session(SESSION_OF_W, &computer, words));

    for act in EACH_THAT_WRITES {
        assert_done(&runs(act.on("paint-the-door")));
    }
    assert_done(&runs(vec!["list".to_owned()]));

    let said = server.seen().said();
    let told: Vec<_> = said
        .iter()
        .filter(|said| said.contains("paint-the-door") || said.starts_with("GET /works?"))
        .collect();
    assert_eq!(told.len(), COMMANDS, "{said:#?}");
    for told in told {
        assert!(told.contains(W), "{told}");
        assert!(!told.contains(PRINTED), "{told}");
    }
}

#[test]
fn the_whole_id_in_the_record() {
    let session = answered_for(W);
    holds_the_id(&session.computer, W, SESSION_OF_W);

    session_of_the_claim(&session, SESSION_OF_W);

    assert_eq!(session.bodies(), [body_of_a_claim(W)]);
}

#[test]
fn the_work_of_the_session_ended() {
    let session =
        SessionOnTheRecord::with(vec![Reply::taken(), CLAIM.done_for("move-the-button", W)]);
    holds_the_id(&session.computer, W, PRINTED);
    assert_done(&session.runs_in(SESSION_OF_W, ["complete", W]));

    session_of_the_claim(&session, SESSION_OF_W);

    assert_eq!(session.bodies()[1], body_of_a_claim(W));
}

#[test]
fn another_session() {
    const NEIGHBOR: &str = "7c5dcf5e-1c0e-4b7e-8b1a-6f0d2a9c4e55";
    const NO_ID: &str = "7c5dcf5d1-1c0e-4b7e-8b1a-6f0d2a9c4e5";
    let session = SessionOnTheRecord::with(vec![
        CLAIM.done(),
        CLAIM.done_for("move-the-button", NEIGHBOR),
    ]);
    holds_the_id(&session.computer, W, PRINTED);

    session_of_the_claim(&session, S);
    line_of_a_failure(&session.runs_in(NO_ID, CLAIM.words()));
    session_of_the_claim(&session, NEIGHBOR);

    assert_eq!(session.bodies(), [S, NEIGHBOR].map(body_of_a_claim));
}

#[test]
fn a_record_that_is_broken() {
    for (id, named) in [(SESSION_OF_W, W), (S, S)] {
        let session = answered_for(named);
        holds_the_id(&session.computer, W, PRINTED);
        fs::write(session.computer.record_file(ANOTHER_WORK), "{").unwrap();

        session_of_the_claim(&session, id);

        assert_eq!(session.bodies(), [body_of_a_claim(named)]);
    }
}

#[test]
fn records_that_cannot_be_listed() {
    for words in [CLAIM.words(), vec!["list".to_owned()]] {
        let session = SessionOnTheRecord::with(Vec::new());
        let records = session.computer.folder().join("works");
        fs::write(&records, "").unwrap();

        let line = line_of_a_failure(&session.runs(words));

        assert_holds_each(&line, &["Nothing was sent", records.to_str().unwrap()]);
        assert_eq!(session.seen().connections, 0);
    }
}

#[test]
fn two_records_of_one_session() {
    let session = SessionOnTheRecord::with(Vec::new());
    for work in [W, ANOTHER_WORK] {
        holds_the_id(&session.computer, work, PRINTED);
    }

    for words in [CLAIM.words(), vec!["list".to_owned()]] {
        let line = line_of_a_failure(&session.runs_in(SESSION_OF_W, words));

        assert_holds_each(&line, &[W, ANOTHER_WORK]);
    }
    assert_eq!(session.seen().connections, 0);
}
