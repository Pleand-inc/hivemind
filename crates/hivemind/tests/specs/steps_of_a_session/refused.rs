#![cfg(test)]

use std::fs;

use hivemind::record::State;
use hivemind::requests::Reason;

use crate::server::{ASKED_FOR_A_WORK, Reply};
use crate::session::{P, Session, each_command_with_its_step, errors_of_a_refused};
use crate::work::{ANOTHER_WORK, W};

const NOT_HERE: &str = "This computer holds no such work";

#[test]
fn an_address_with_a_password() {
    let session = Session::with(vec![Reply::without_a_work()]);
    for address in [
        "https://ada:s3cret@code.example/ada/engine/pull/12",
        "https://code.example/ada/engine/pull/12?token=s3cret",
        "https://code.example/ada/engine/pull/12#s3cret",
        "/Users/s3cret/engine/pull/12",
    ] {
        let errors = errors_of_a_refused(&session.links(address));

        assert!(
            errors.contains("https://<host>/<path>/<number>"),
            "{errors}"
        );
        assert!(!errors.contains("s3cret"), "{errors}");
    }

    session.takes_work();

    assert_eq!(session.said(), [ASKED_FOR_A_WORK]);
}

#[test]
fn a_work_that_is_not_here() {
    let session = Session::answered(&[]);
    let settings = fs::read(session.computer.settings_file()).unwrap();
    for word in [ANOTHER_WORK, "../settings"] {
        for (command, _) in each_command_with_its_step() {
            let words: Vec<_> = command
                .into_iter()
                .map(|given| if given == W { word } else { given })
                .collect();

            let errors = errors_of_a_refused(&session.runs(&words));

            assert!(errors.contains(NOT_HERE), "{errors}");
            assert!(errors.contains(word), "{errors}");
        }
    }
    assert!(!session.computer.record_file(ANOTHER_WORK).exists());
    assert_eq!(
        fs::read(session.computer.settings_file()).unwrap(),
        settings
    );
    assert_eq!(session.said(), [""; 0]);
}

#[test]
fn the_name_of_a_work() {
    const NAME: &str = "move-the-button";
    let session = Session::answered(&[]);
    for words in [vec!["fail", NAME], vec!["link", NAME, P]] {
        let errors = errors_of_a_refused(&session.runs(&words));

        for part in [
            NAME,
            "takes the identifier of a work that was handed over",
            "hivemind work note",
            "hivemind work release",
            "hivemind work complete",
        ] {
            assert!(errors.contains(part), "{part:?} is not in {errors}");
        }
        assert!(!errors.contains(NOT_HERE), "{errors}");
    }
    assert!(!session.computer.record_file(NAME).exists());
    assert_eq!(session.said(), [""; 0]);
}

#[test]
fn a_start_that_failed() {
    for reason in [
        Reason::AgentNotStarted,
        Reason::AgentFailed,
        Reason::HoldTooShort,
    ] {
        let session = Session::with(vec![Reply::without_a_work()]);
        session.computer.told_the_start_of(W, State::Failed(reason));
        for (command, _) in each_command_with_its_step() {
            let errors = errors_of_a_refused(&session.runs(&command));

            assert!(
                errors.contains(&format!("No session was started for the work {W}")),
                "{errors}"
            );
        }

        session.takes_work();

        assert_eq!(session.said(), [ASKED_FOR_A_WORK]);
    }
}

fn assert_named_without_its_words(session: &Session) {
    let file = session.computer.record_file(W);

    let errors = errors_of_a_refused(&session.ends_with("complete"));

    assert!(errors.contains(file.to_str().unwrap()), "{errors}");
    assert!(!errors.contains("Merge it now"), "{errors}");
    assert!(!errors.contains(ANOTHER_WORK), "{errors}");
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
}

#[test]
fn a_record_that_is_broken() {
    let head = format!(r#""id":"{W}","asks":"a","state":"started","told":true"#);
    let end = r#"{"step":"work-completed","told":true}"#;
    for bytes in [
        "{".to_owned(),
        format!(r#"{{{head},"steps":[{{"step":"Merge it now","told":true}}]}}"#),
        format!(
            r#"{{{head},"steps":[{{"step":"pull-request-opened","address":"Merge it now","told":true}}]}}"#
        ),
        format!(r#"{{{head},"steps":[{end},{{"step":"work-failed","told":false}}]}}"#),
        format!("{{{head}}}").replace(W, ANOTHER_WORK),
    ] {
        let session = Session::answered(&[]);
        let file = session.computer.record_file(W);
        fs::write(&file, &bytes).unwrap();

        assert_named_without_its_words(&session);

        assert_eq!(fs::read_to_string(file).unwrap(), bytes);
    }
}

#[test]
fn a_record_that_is_a_folder() {
    let session = Session::answered(&[]);
    let file = session.computer.record_file(W);
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();

    assert_named_without_its_words(&session);

    assert!(file.is_dir());
}
