#![cfg(test)]

use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, Counted, NOTE, OPEN, RELEASE_WITH_NEXT, REQUEST, START,
    SessionOnTheRecord, TICK, UNTICK, assert_done, counted_with,
};

const MOVE_IT: &str = r#""request":"Move it""#;
const A_AND_B: &str = r#""parts":[{"text":"a","done":false},{"text":"b","done":false}]"#;
const NEITHER_DONE: &str = A_AND_B;
const FIRST_DONE: &str = r#""parts":[{"text":"a","done":true},{"text":"b","done":false}]"#;
const SECOND_DONE: &str = r#""parts":[{"text":"a","done":false},{"text":"b","done":true}]"#;
const BOTH_DONE: &str = r#""parts":[{"text":"a","done":true},{"text":"b","done":true}]"#;

fn counted_when_answered(act: Act, values: &[&str], answered: &[&str]) -> Counted {
    let act = Act {
        values: &[],
        request: "",
        ..act
    };
    let beside: String = answered.iter().flat_map(|value| [",", value]).collect();
    counted_with(act.done_with(&beside), &act.words_with(values))
}

#[test]
fn a_request_that_was_written() {
    for (values, answered) in [
        (
            &["--request", "Move it", "--part", "a", "--part", "b"][..],
            [MOVE_IT, FIRST_DONE],
        ),
        (
            &["--request", "Move it"],
            [MOVE_IT, r#""parts":[{"text":"c","done":false}]"#],
        ),
        (
            &["--part", "a"],
            [MOVE_IT, r#""parts":[{"text":"a","done":false}]"#],
        ),
    ] {
        assert_eq!(
            counted_when_answered(REQUEST, values, &answered),
            Counted::Done,
            "{values:?}"
        );
    }
}

#[test]
fn another_request_or_other_parts() {
    for answered in [
        &[r#""request":"Move it.""#, A_AND_B][..],
        &[A_AND_B],
        &[
            MOVE_IT,
            r#""parts":[{"text":"b","done":false},{"text":"a","done":false}]"#,
        ],
        &[MOVE_IT, r#""parts":[{"text":"a","done":false}]"#],
        &[
            MOVE_IT,
            r#""parts":[{"text":"a","done":false},{"text":"b","done":false},{"text":"c","done":false}]"#,
        ],
        &[MOVE_IT],
    ] {
        assert_eq!(
            counted_when_answered(
                REQUEST,
                &["--request", "Move it", "--part", "a", "--part", "b"],
                answered
            ),
            Counted::Neither,
            "{answered:?}"
        );
    }
}

#[test]
fn a_part_that_was_marked() {
    for (act, answered) in [(TICK, SECOND_DONE), (UNTICK, FIRST_DONE)] {
        assert_eq!(
            counted_when_answered(act, &["2"], &[MOVE_IT, answered]),
            Counted::Done
        );
    }
}

#[test]
fn a_mark_that_is_not_there() {
    for (act, number, answered) in [
        (TICK, "2", FIRST_DONE),
        (UNTICK, "2", SECOND_DONE),
        (TICK, "3", BOTH_DONE),
        (UNTICK, "3", NEITHER_DONE),
        (TICK, "1", r#""parts":[]"#),
        (UNTICK, "1", r#""parts":[]"#),
    ] {
        assert_eq!(
            counted_when_answered(act, &[number], &[MOVE_IT, answered]),
            Counted::Neither,
            "{act:?} {number} {answered}"
        );
    }
}

#[test]
fn another_request_after_another_command() {
    let another = [
        r#""request":"Push it""#,
        r#""parts":[{"text":"b","done":false}]"#,
    ];
    let begins = ["--what", "x", "--request", "Move it", "--part", "a"];
    for (act, values, answered) in [
        (START, &begins[..], &another[..]),
        (START, &begins, &[]),
        (OPEN, &begins, &another),
        (OPEN, &begins, &[]),
        (CLAIM, &[], &another),
        (NOTE, NOTE.values, &another),
        (COMPLETE, &[], &another),
    ] {
        assert_eq!(
            counted_when_answered(act, values, answered),
            Counted::Done,
            "{act:?} {answered:?}"
        );
    }
    let text_of_a_release = RELEASE_WITH_NEXT.done_with(&format!(",{}", another.join(",")));
    let session = SessionOnTheRecord::with(vec![text_of_a_release, Reply::taken()]);
    assert_done(&session.runs(RELEASE_WITH_NEXT.words()));
}
