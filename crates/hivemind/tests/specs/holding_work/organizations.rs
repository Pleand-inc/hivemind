#![cfg(test)]

use std::fs;

use hivemind::record::State;

use crate::appending::{FREE, done_after, the_list};
use crate::runs::ran_with;
use crate::session_on_the_record::{
    APPEND, EACH_THAT_WRITES, NOTE, START, SessionOnTheRecord, assert_done, patched, put,
};
use crate::work::W;

#[test]
fn each_command_with_each_option() {
    for (options, answered, named) in [
        (
            vec!["--organization", "Lifts & Sons"],
            r#","organization":"Lifts & Sons""#,
            "organization=Lifts%20%26%20Sons",
        ),
        (
            vec!["--organization", "org-1"],
            r#","organization":"org-1""#,
            "organization=org-1",
        ),
        (
            vec!["--without-organization"],
            r#","organization":null"#,
            "organization=",
        ),
        (vec![], "", ""),
    ] {
        let session = SessionOnTheRecord::with(
            [
                EACH_THAT_WRITES.map(|act| act.done_with(answered)).to_vec(),
                done_after(FREE, answered),
            ]
            .concat(),
        );
        for act in EACH_THAT_WRITES.into_iter().chain([APPEND]) {
            assert_done(&session.runs(act.words_with(&options)));
        }

        let said = session.said();

        assert_eq!(said.len(), EACH_THAT_WRITES.len() + 4);
        assert!(said.contains(&the_list()), "{said:?}");
        for said in said.into_iter().filter(|said| *said != the_list()) {
            assert_eq!(said.contains("organization"), !named.is_empty(), "{said}");
            assert!(said.contains(&format!("{named} ")), "{said}");
        }
    }
}

#[test]
fn a_folder_a_file_and_a_variable_that_name_an_organization() {
    let session = SessionOnTheRecord::with(vec![START.done()]);
    let folder = session.computer.home().join("srv/projects/Acme");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(".organization"), "Acme").unwrap();

    assert_done(&ran_with(
        session
            .command(START.words())
            .current_dir(folder)
            .env("ORGANIZATION", "Acme")
            .env("HIVEMIND_ORGANIZATION", "Acme"),
    ));

    assert_eq!(
        session.said(),
        [put(
            r#"{"state":"held","what":"Move the button to the left"}"#
        )]
    );
}

#[test]
fn a_command_after_one_that_named_an_organization() {
    let session = SessionOnTheRecord::with(vec![
        START.done_with(r#","organization":"Acme""#),
        NOTE.done_with(r#","organization":"Acme""#),
    ]);

    assert_done(&session.runs(START.words_with(&["--organization", "Acme"])));
    assert_done(&session.runs(NOTE.words()));

    assert_eq!(session.said()[1], patched(r#"{"progress":"Half of it"}"#));
}

#[test]
fn a_work_that_was_handed_over() {
    for options in [
        vec!["--organization", "Acme"],
        vec!["--without-organization"],
    ] {
        let session = SessionOnTheRecord::with(Vec::new());
        session.computer.told_the_start_of(W, State::Started);
        let record = session.computer.record_of(W);

        let ran = session.runs([vec!["complete", W], options].concat());

        let errors = ran.errors();
        assert_eq!(ran.status, Some(2), "{errors}");
        assert_eq!(ran.output, "");
        assert!(
            errors.contains("a work that was handed over takes no organization"),
            "{errors}"
        );
        assert_eq!(session.computer.record_of(W), record);
        assert_eq!(session.seen().connections, 0);
    }
}
