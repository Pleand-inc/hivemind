#![cfg(test)]

use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, Counted, EACH_THAT_WRITES, NOTE, OPEN, RELEASE, REQUEST, START,
    SessionOnTheRecord, TAKING_OVER, TICK, UNTICK, counted_after, line_of_a_refusal, refused_with,
};

const HOLDER: &str = r#","holder":{"session":"0a1b2c3d"}"#;
const ON_A_WORK_THAT_IS_THERE: [Act; 7] = [CLAIM, REQUEST, TICK, UNTICK, NOTE, RELEASE, COMPLETE];
const OF_THE_HOLDER: [Act; 6] = [REQUEST, TICK, UNTICK, NOTE, RELEASE, COMPLETE];

fn assert_refused(act: Act, word: &str, beside: &str) {
    assert_eq!(
        counted_after(refused_with(word, beside), act),
        Counted::Refused,
        "{act:?} {word} {beside}"
    );
}

#[test]
fn each_word() {
    for (word, acts, fields) in [
        ("exists", &[START, OPEN][..], &[HOLDER, ""][..]),
        ("held", &[CLAIM, TAKING_OVER], &[HOLDER, ""]),
        ("no-words", &[TAKING_OVER], &[HOLDER, ""]),
        ("name-not-said", &[TAKING_OVER], &[HOLDER, ""]),
        ("not-holder", &OF_THE_HOLDER, &[HOLDER, ""]),
        ("not-held", &OF_THE_HOLDER, &[""]),
        ("done", &ON_A_WORK_THAT_IS_THERE, &[""]),
        ("missing", &ON_A_WORK_THAT_IS_THERE, &[""]),
        ("bad-request", &[START, OPEN, REQUEST], &[""]),
        ("no-part", &[TICK, UNTICK], &[""]),
        ("branch-taken", &[NOTE], &[r#","work":"move-the-door""#]),
        ("handed-over", &[RELEASE, COMPLETE], &[""]),
        ("unknown-organisation", &EACH_THAT_WRITES, &[""]),
        (
            "ambiguous-organisation",
            &EACH_THAT_WRITES,
            &[r#","organisations":["org-1","org-2"]"#, ""],
        ),
        (
            "held-twice",
            &OF_THE_HOLDER,
            &[r#","organisations":["Acme",null]"#, ""],
        ),
        ("session-of-another-computer", &EACH_THAT_WRITES, &[""]),
    ] {
        for act in acts {
            for beside in fields {
                assert_refused(*act, word, beside);
            }
        }
    }
}

#[test]
fn a_word_that_the_spec_does_not_name() {
    for word in ["no-place-for-works", "limit-500", &"a".repeat(50)] {
        assert_refused(START, word, "");
    }
}

#[test]
fn a_field_of_another_form_beside_the_word() {
    let line_after = |act: Act, word: &str, beside: &str| {
        let session = SessionOnTheRecord::with(vec![refused_with(word, beside)]);
        line_of_a_refusal(&session.runs(act.words()))
    };
    for (act, word, field, values) in [
        (CLAIM, "held", "holder", &["{}", "7"][..]),
        (NOTE, "branch-taken", "work", &["7"]),
        (
            COMPLETE,
            "held-twice",
            "organisations",
            &[r#""Acme""#, "[7]"],
        ),
    ] {
        let without_the_field = line_after(act, word, "");
        for value in values {
            let beside = format!(r#","{field}":{value}"#);

            assert_eq!(line_after(act, word, &beside), without_the_field);
        }
    }
}

#[test]
fn a_word_of_another_command() {
    assert_refused(START, "held", "");
    assert_refused(CLAIM, "exists", "");
}
