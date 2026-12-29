#![cfg(test)]

use hivemind_rules::{ALLOW, DENY, NOTHING, decision_on};

#[test]
fn the_answer_decides_an_open_question() {
    for (answer, decision) in [
        (NOTHING, NOTHING),
        (ALLOW, ALLOW),
        (DENY, DENY),
        (3, NOTHING),
        (u8::MAX, NOTHING),
    ] {
        assert_eq!(decision_on(answer, false, true), decision, "{answer}");
    }
}

#[test]
fn an_input_that_was_cut_can_be_denied_and_not_allowed() {
    for (answer, decision) in [(NOTHING, NOTHING), (ALLOW, NOTHING), (DENY, DENY)] {
        assert_eq!(decision_on(answer, true, true), decision, "{answer}");
    }
}

#[test]
fn no_answer_decides_a_question_that_ended() {
    for answer in [NOTHING, ALLOW, DENY] {
        for cut in [false, true] {
            assert_eq!(decision_on(answer, cut, false), NOTHING, "{answer}, {cut}");
        }
    }
}
