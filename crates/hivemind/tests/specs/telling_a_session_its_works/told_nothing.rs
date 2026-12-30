#![cfg(test)]

use std::fs;

use super::{HOLDS_MOVE_THE_BUTTON, Start, list_of};
use crate::hook_of_claude_code::{ATTENDED, assert_done};
use crate::runs::ran_with;
use crate::session_on_the_record::PRINTED;
use crate::work::W;

fn assert_is_told_nothing(start: Start, variables: &[(&str, &str)]) {
    let hook = ran_with(
        start
            .hook_of_the_session_of_w()
            .envs(variables.iter().copied()),
    );

    assert_done(&hook);
    assert_eq!(hook.output, "", "{variables:?}");
    assert_eq!(start.said(), [""; 0], "{variables:?}");
}

#[test]
fn sessions_that_nobody_attends() {
    let without_a_record = || Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    assert_is_told_nothing(without_a_record(), &[]);
    assert_is_told_nothing(
        without_a_record(),
        &[("CLAUDE_CODE_REMOTE", "true"), (ATTENDED, "1")],
    );

    let whose_records_cannot_be_listed = without_a_record();
    let folder = whose_records_cannot_be_listed.session.computer.folder();
    fs::remove_dir_all(&folder).unwrap();
    fs::write(folder, "").unwrap();
    assert_is_told_nothing(whose_records_cannot_be_listed, &[]);
}

#[test]
fn a_session_that_nobody_attends_without_an_id_or_a_home() {
    for variable in ["HOME", "CLAUDE_CODE_SESSION_ID"] {
        let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));

        let hook = ran_with(start.hook_of_the_session_of_w().env_remove(variable));

        assert_done(&hook);
        assert_eq!(hook.output, "", "{variable}");
        assert_eq!(start.said(), [""; 0], "{variable}");
    }
}

#[test]
fn a_cloud_session_that_a_record_names() {
    for attended in ["0", "1"] {
        let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
        start
            .session
            .computer
            .holds_the_id_of_a_session_of(W, PRINTED);

        assert_is_told_nothing(
            start,
            &[("CLAUDE_CODE_REMOTE", "true"), (ATTENDED, attended)],
        );
    }
}
