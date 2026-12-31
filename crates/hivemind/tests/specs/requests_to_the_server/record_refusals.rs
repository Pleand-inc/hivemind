#![cfg(test)]

use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, Counted, EACH_THAT_WRITES, NOTE, NOTE_WITH_A_BRANCH, OPEN,
    OPEN_FOR_A_PERSON, RELEASE, RELEASE_WITH_NEXT, REQUEST, START, SessionOnTheRecord, TAKING_OVER,
    TICK, UNTICK, assert_holds_each, counted_after, line_of_a_refusal, refusal, refused_with,
};

const HOLDER: &str = r#","holder":{"session":"0a1b2c3d"}"#;
const ON_A_WORK_THAT_IS_NOT_DONE: [Act; 7] = [
    CLAIM,
    REQUEST,
    TICK,
    UNTICK,
    NOTE,
    RELEASE_WITH_NEXT,
    COMPLETE,
];
const ON_A_WORK_THAT_IS_THERE: [Act; 7] = [CLAIM, REQUEST, TICK, UNTICK, NOTE, RELEASE, COMPLETE];
const OF_THE_HOLDER: [Act; 6] = [REQUEST, TICK, UNTICK, NOTE, RELEASE_WITH_NEXT, COMPLETE];
const ON_A_WORK_WHOSE_PLACE_CAN_BE_LEFT_OUT: [Act; 6] =
    [REQUEST, TICK, UNTICK, NOTE, RELEASE, COMPLETE];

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
        ("done", &ON_A_WORK_THAT_IS_NOT_DONE, &[""]),
        ("missing", &ON_A_WORK_THAT_IS_THERE, &[""]),
        ("bad-request", &[START, OPEN, REQUEST], &[""]),
        ("no-part", &[TICK, UNTICK], &[""]),
        (
            "branch-taken",
            &[NOTE_WITH_A_BRANCH],
            &[r#","work":"move-the-door""#],
        ),
        ("handed-over", &[RELEASE, COMPLETE], &[""]),
        ("unknown-organization", &EACH_THAT_WRITES, &[""]),
        (
            "ambiguous-organization",
            &EACH_THAT_WRITES,
            &[r#","organizations":["org-1","org-2"]"#, ""],
        ),
        (
            "held-twice",
            &ON_A_WORK_WHOSE_PLACE_CAN_BE_LEFT_OUT,
            &[r#","organizations":["Acme",null]"#, ""],
        ),
        ("session-of-another-computer", &EACH_THAT_WRITES, &[""]),
        ("unknown-person", &[OPEN_FOR_A_PERSON], &[""]),
        ("ambiguous-person", &[OPEN_FOR_A_PERSON], &[""]),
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
    for (status, word) in [
        (409, "no-place-for-works"),
        (409, "limit-500"),
        (404, &"a".repeat(50)),
        (400, "no-form"),
    ] {
        assert_eq!(
            counted_after(Reply::of(status, &refusal(word, "")), START),
            Counted::Refused,
            "{status} {word}"
        );
    }
}

#[test]
fn a_field_beside_the_word_that_the_spec_does_not_name() {
    let beside_the_word =
        r#","target":"name","details":[{"code":"held"}],"innererror":{"code":"held"}"#;
    let beside_the_error = refusal("exists", "").replacen('{', r#"{"queue":7,"#, 1);

    assert_refused(START, "exists", beside_the_word);
    assert_eq!(
        counted_after(Reply::of(409, &beside_the_error), START),
        Counted::Refused
    );
}

#[test]
fn a_message_that_is_missing_or_has_another_form() {
    let whole = refusal("exists", "");
    for message in ["", r#","message":7"#] {
        let body = whole.replace(r#","message":"Ask at the desk.""#, message);
        assert_ne!(body, whole);

        assert_eq!(
            counted_after(Reply::of(409, &body), START),
            Counted::Refused,
            "{body}"
        );
    }
}

#[test]
fn a_word_with_the_status_of_another_one() {
    for (status, word) in [(409, "missing"), (404, "held"), (400, "done")] {
        let line_after =
            |reply| line_of_a_refusal(&SessionOnTheRecord::with(vec![reply]).runs(CLAIM.words()));

        assert_eq!(
            line_after(Reply::of(status, &refusal(word, ""))),
            line_after(refused_with(word, "")),
            "{status} {word}"
        );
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
        (NOTE_WITH_A_BRANCH, "branch-taken", "work", &["7"]),
        (
            COMPLETE,
            "held-twice",
            "organizations",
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
fn the_words_on_a_person() {
    let line_after = |word: &str, beside: &str| {
        let session = SessionOnTheRecord::with(vec![refused_with(word, beside)]);
        line_of_a_refusal(&session.runs(OPEN_FOR_A_PERSON.words()))
    };

    assert_holds_each(
        &line_after("unknown-person", ""),
        &["knows no such person", "Ada"],
    );
    let without_the_field = line_after("ambiguous-person", "");
    assert_holds_each(&without_the_field, &["more than one person"]);
    let with_two = line_after("ambiguous-person", r#","persons":["Ada Park","Ada Lee"]"#);
    assert_holds_each(&with_two, &["--for 'Ada Park'", "--for 'Ada Lee'"]);
    for persons in [r#""Ada Park""#, "[7]"] {
        assert_eq!(
            line_after("ambiguous-person", &format!(r#","persons":{persons}"#)),
            without_the_field
        );
    }
}

#[test]
fn a_word_of_another_command() {
    assert_refused(START, "held", "");
    assert_refused(CLAIM, "exists", "");
}
