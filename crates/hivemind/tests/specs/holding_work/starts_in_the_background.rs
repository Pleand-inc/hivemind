#![cfg(test)]

use crate::conversation::{
    ASKED, WORDS, assert_finds_nothing, assert_sends, in_json, sent_while_the_session_worked,
    session_that_was_told, typed, typed_with,
};

fn typed_in_the_background(text: &str) -> String {
    typed_with(&in_json(text), r#","sessionKind":"bg""#)
}

#[test]
fn the_text_of_the_start() {
    let put_in_by_claude_code = r#"{"type":"user","message":{"content":"The human went on"}}"#;
    for before in [vec![], vec![put_in_by_claude_code.to_owned()]] {
        let lines = [before, vec![typed_in_the_background(ASKED)]].concat();

        assert_finds_nothing(session_that_was_told(&lines), WORDS);
    }
}

#[test]
fn a_start_in_the_form_of_a_message_that_was_sent_while_the_session_worked() {
    let start =
        sent_while_the_session_worked(&in_json(ASKED)).replacen('{', r#"{"sessionKind":"bg","#, 1);

    assert_finds_nothing(session_that_was_told(&[start]), WORDS);
}

#[test]
fn a_person_who_opened_the_session() {
    assert_sends(
        session_that_was_told(&[
            typed_in_the_background("Go on"),
            typed_in_the_background(ASKED),
        ]),
        WORDS,
    );
}

#[test]
fn a_person_who_opened_a_session_that_was_started_with_a_picture_alone() {
    let started_with_a_picture = typed_with(r#"[{"type":"image"}]"#, r#","sessionKind":"bg""#);

    assert_sends(
        session_that_was_told(&[started_with_a_picture, typed_in_the_background(ASKED)]),
        WORDS,
    );
}

#[test]
fn the_first_message_of_a_session_at_a_terminal() {
    assert_sends(session_that_was_told(&[typed(ASKED)]), WORDS);
}
