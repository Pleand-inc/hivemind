#![cfg(test)]

use std::fs;

use hivemind::record::State;

use crate::runs::ran_with;
use crate::session_on_the_record::{
    CLAIM, EACH_THAT_WRITES, NOTE, S, START, SessionOnTheRecord, assert_done,
};
use crate::work::W;

#[test]
fn each_command_with_each_option() {
    for (options, answered, named) in [
        (
            vec!["--organisation", "Lifts & Sons"],
            r#","organisation":"Lifts & Sons""#,
            r#""organisation":"Lifts & Sons"}"#,
        ),
        (
            vec!["--without-organisation"],
            r#","organisation":null"#,
            r#""organisation":null}"#,
        ),
        (vec![], "", ""),
    ] {
        let session =
            SessionOnTheRecord::with(EACH_THAT_WRITES.map(|act| act.done_with(answered)).to_vec());
        for act in EACH_THAT_WRITES {
            assert_done(&session.runs(act.words_with(&options)));
        }

        let bodies = session.bodies();

        assert_eq!(bodies.len(), EACH_THAT_WRITES.len());
        for body in bodies {
            assert_eq!(body.contains("organisation"), !named.is_empty(), "{body}");
            assert!(body.ends_with(named), "{body}");
        }
    }
}

#[test]
fn an_identifier() {
    let session = SessionOnTheRecord::with(vec![CLAIM.done_with(r#","organisation":"org-1""#)]);

    assert_done(&session.runs(CLAIM.words_with(&["--organisation", "org-1"])));

    assert_eq!(
        session.bodies(),
        [format!(r#"{{"session":"{S}","organisation":"org-1"}}"#)]
    );
}

#[test]
fn a_folder_a_file_and_a_variable_that_name_an_organisation() {
    let session = SessionOnTheRecord::with(vec![START.done()]);
    let folder = session.computer.home().join("srv/projects/Acme");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(".organisation"), "Acme").unwrap();

    assert_done(&ran_with(
        session
            .command(START.words())
            .current_dir(folder)
            .env("ORGANISATION", "Acme")
            .env("HIVEMIND_ORGANISATION", "Acme"),
    ));

    assert_eq!(
        session.bodies(),
        [format!(
            r#"{{"session":"{S}","what":"Move the button to the left"}}"#
        )]
    );
}

#[test]
fn a_command_after_one_that_named_an_organisation() {
    let session = SessionOnTheRecord::with(vec![
        START.done_with(r#","organisation":"Acme""#),
        NOTE.done_with(r#","organisation":"Acme""#),
    ]);

    assert_done(&session.runs(START.words_with(&["--organisation", "Acme"])));
    assert_done(&session.runs(NOTE.words()));

    assert_eq!(
        session.bodies()[1],
        format!(r#"{{"session":"{S}","progress":"Half of it"}}"#)
    );
}

#[test]
fn a_work_that_was_handed_over() {
    for options in [
        vec!["--organisation", "Acme"],
        vec!["--without-organisation"],
    ] {
        let session = SessionOnTheRecord::with(Vec::new());
        session.computer.told_the_start_of(W, State::Started);
        let record = session.computer.record_of(W);

        let ran = session.runs([vec!["complete", W], options].concat());

        let errors = ran.errors();
        assert_eq!(ran.status, Some(2), "{errors}");
        assert_eq!(ran.output, "");
        assert!(
            errors.contains("a work that was handed over takes no organisation"),
            "{errors}"
        );
        assert_eq!(session.computer.record_of(W), record);
        assert_eq!(session.seen().connections, 0);
    }
}
