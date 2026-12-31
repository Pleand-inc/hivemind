#![cfg(test)]

use std::fs;

use hivemind::process::Process;
use hivemind::record::{self, Record, State};
use hivemind::requests::Reason;
use hivemind::steps::Steps;

use crate::computer::Computer;
use crate::session::{P, Session, answered_with, assert_taken};
use crate::work::{W, w};

fn record_with(state: State, told: bool) -> Record {
    Record {
        id: w(),
        asks: "\"a\"\u{0}\r\n\u{2028}é".to_owned(),
        state,
        told,
        session: None,
        ends_at: None,
        steps: Steps::default(),
    }
}

#[test]
fn the_process_of_a_session_is_read_as_it_was_written() {
    let computer = Computer::new();
    for (boot, written) in [
        (None, "null"),
        (Some("6f1c0a7e-2d3b".to_owned()), r#""6f1c0a7e-2d3b""#),
    ] {
        let process = Process {
            number: 4711,
            began: 1_798_486_059_274_294,
            boot,
        };
        computer.holds_a_session_of(W, process.clone());

        let text = fs::read_to_string(computer.record_file(W)).unwrap();
        assert!(
            text.contains(&format!(
                r#""session":{{"id":"7c5dcf5d","process":4711,"began":1798486059274294,"boot":{written}}}"#
            )),
            "{text}"
        );
        assert_eq!(computer.record_of(W).session.unwrap().process, process);
    }
}

#[test]
fn a_step_that_is_kept_leaves_the_process_of_the_session_in_the_record() {
    let session = Session::answered(&[204]);
    let process = Process {
        number: 4711,
        began: 7,
        boot: None,
    };
    session.computer.holds_a_session_of(W, process.clone());

    assert_taken(&session.links(P));

    let kept = session.computer.record_of(W).session.unwrap();
    assert_eq!(kept.process, process);
}

#[test]
fn a_record_is_read_as_it_was_written() {
    let computer = Computer::new();
    for state in [
        State::Starting,
        State::Started,
        State::Failed(Reason::AgentNotStarted),
        State::Failed(Reason::AgentFailed),
        State::Failed(Reason::HoldTooShort),
        State::Failed(Reason::OutcomeUnknown),
    ] {
        for told in [false, true] {
            record_with(state, told).write(&computer.own()).unwrap();

            let read = record::of_the_work(&computer.own(), w()).unwrap();

            assert_eq!(read, Some(record_with(state, told)));
        }
    }
}

#[test]
fn a_failed_start_is_kept_with_the_word_that_the_server_gets() {
    let computer = Computer::new();
    for reason in [
        Reason::AgentNotStarted,
        Reason::AgentFailed,
        Reason::HoldTooShort,
        Reason::OutcomeUnknown,
    ] {
        record_with(State::Failed(reason), false)
            .write(&computer.own())
            .unwrap();

        let written = fs::read_to_string(computer.record_file(W)).unwrap();

        assert!(written.contains(&format!(r#""state":{{"failed":"{}"}}"#, reason.word())));
    }
}

#[test]
fn the_steps_of_a_session_are_kept_with_the_words_that_the_server_gets() {
    for (command, word) in [("complete", "work-completed"), ("fail", "work-failed")] {
        let session = Session::with(answered_with(&[204, 500]));
        session.links(P);
        session.ends_with(command);

        let written = fs::read_to_string(session.computer.record_file(W)).unwrap();

        let steps = format!(
            r#""steps":[{{"step":"pull-request-opened","address":"{P}","told":true}},{{"step":"{word}","told":false}}]"#
        );
        assert!(written.contains(&steps), "{written}");
    }
}
