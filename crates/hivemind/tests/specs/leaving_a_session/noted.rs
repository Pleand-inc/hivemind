#![cfg(test)]

use std::fs;
use std::process::Command;

use super::{assert_ends_without_a_word, input_of_an_end_with};
use crate::bridges::{
    OTHER, T, assert_has_no_note_of_an_end, hook_of_t, is_told_the_end_of_t,
    names_of_the_notes_of_ends, opened_through_a_bridge, without_works_answered,
};
use crate::companions::{OpenSession, hook_on};
use crate::computer::{Computer, mode_of};
use crate::leaving_a_session::ended_for;
use crate::runs::start_with;
use crate::session_on_the_record::S;
use crate::work::W;

fn assert_that_an_end_leaves_no_note(beside: &str, computer: &Computer, hook: &mut Command) {
    let ran = start_with(&input_of_an_end_with(beside), hook).ended();

    assert_ends_without_a_word(&ran);
    assert_has_no_note_of_an_end(computer);
}

#[test]
fn what_a_note_of_an_end_holds() {
    let session = without_works_answered(Vec::new());
    let computer = &session.computer;
    let folder = computer.home().join("Users/ada/engine");
    fs::create_dir_all(&folder).unwrap();
    let open = opened_through_a_bridge();

    let hook = ended_for(
        OTHER,
        hook_of_t(computer, &open.process).current_dir(&folder),
    );

    assert_ends_without_a_word(&hook);
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    let name = format!("{}-{}", open.process.number, open.process.began);
    assert_eq!(names_of_the_notes_of_ends(computer), [name.as_str()]);
    let notes = computer.folder().join("ended");
    let note = notes.join(name);
    assert_eq!(fs::read_to_string(&note).unwrap(), T);
    assert_eq!(mode_of(&note), 0o600);
    assert_eq!(mode_of(&notes), 0o700);
}

#[test]
fn ends_without_a_note() {
    let session = without_works_answered(Vec::new());
    let computer = &session.computer;
    let at_a_terminal = OpenSession::new();
    let open = opened_through_a_bridge();
    let hook = || hook_of_t(computer, &open.process);
    let other = r#","reason":"other""#;

    assert_that_an_end_leaves_no_note(
        other,
        computer,
        &mut hook_on(computer, &at_a_terminal.process),
    );
    for beside in [
        r#","reason":"prompt_input_exit""#,
        r#","reason":"clear""#,
        r#","reason":"resume""#,
        r#","reason":"logout""#,
        r#","reason":"a-later-word""#,
        r#","reason":7"#,
        "",
    ] {
        assert_that_an_end_leaves_no_note(beside, computer, &mut hook());
    }
    let mut in_the_cloud = hook();
    in_the_cloud.env("CLAUDE_CODE_REMOTE", "true");
    assert_that_an_end_leaves_no_note(other, computer, &mut in_the_cloud);
    computer.holds_the_id_of_a_session_of(W, T);
    assert_that_an_end_leaves_no_note(other, computer, &mut hook());
}

#[test]
fn a_note_of_an_end_that_cannot_be_written() {
    let session = without_works_answered(Vec::new());
    let file = session.computer.folder().join("ended");
    fs::write(&file, S).unwrap();
    let open = opened_through_a_bridge();

    is_told_the_end_of_t(&session.computer, &open.process);

    assert_eq!(fs::read_to_string(file).unwrap(), S);
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
}
