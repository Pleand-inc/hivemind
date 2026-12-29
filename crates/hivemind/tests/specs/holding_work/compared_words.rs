#![cfg(test)]

use crate::conversation::{
    WORDS, assert_finds_nothing, assert_sends, session_that_was_told, typed, typed_with,
};

#[test]
fn other_white_space() {
    for (message, words) in [
        ("Please take  over\n\tmove-the-button", WORDS),
        (
            "Please take over move-the-button",
            " take\nover  move-the-button\n",
        ),
    ] {
        assert_sends(session_that_was_told(&[typed(message)]), words);
    }
}

#[test]
fn other_characters() {
    for words in [
        "Take over move-the-button",
        "takeover move-the-button",
        "take over move-the-button.",
        "over take move-the-button",
    ] {
        assert_finds_nothing(
            session_that_was_told(&[typed("Please take over move-the-button from the other one")]),
            words,
        );
    }
}

#[test]
fn words_of_two_texts() {
    for lines in [
        vec![typed("take over"), typed("move-the-button")],
        vec![typed_with(
            r#"[{"type":"text","text":"take over"},{"type":"text","text":"move-the-button"}]"#,
            "",
        )],
    ] {
        assert_finds_nothing(session_that_was_told(&lines), WORDS);
    }
}

#[test]
fn words_that_begin_or_end_inside_a_longer_word() {
    for message in [
        "Please take over move-the-button-again",
        "Please take over move-the-button2",
        "Please retake over move-the-button",
    ] {
        assert_finds_nothing(session_that_was_told(&[typed(message)]), WORDS);
    }
}

#[test]
fn words_beside_other_characters() {
    for message in [
        "(take over move-the-button)",
        "take over move-the-button\u{b97c}",
        "take over move-the-button-again, no, take over move-the-button.",
    ] {
        assert_sends(session_that_was_told(&[typed(message)]), WORDS);
    }
}

#[test]
fn words_that_begin_or_end_with_another_character_than_those_of_a_name() {
    assert_sends(
        session_that_was_told(&[typed("Ada:(take over move-the-button)now")]),
        "(take over move-the-button)",
    );
}

#[test]
fn words_that_overlap_themselves() {
    assert_sends(
        session_that_was_told(&[typed("a-lift lift lift")]),
        "lift lift",
    );
}
