#![cfg(test)]

use crate::server::{Reply, answer_with};
use crate::session_on_the_record::{
    Act, Counted, NOTE, NOTE_WITH_A_BRANCH, RELEASE, RELEASE_WITH_NEXT, S, SessionOnTheRecord,
    added_the_branch, both_done, counted, counted_after, given_back, patched, refused_with,
};

const THE_BRANCH: &str = r#"{"repository":"engine","name":"feat/move"}"#;

fn counted_and_said(act: Act, replies: Vec<Reply>) -> (Counted, Vec<String>) {
    let session = SessionOnTheRecord::with(replies);
    let counted = counted(&session.runs(act.words()));
    (counted, session.said())
}

fn assert_that_the_first_ends_it(act: Act, refused: [Reply; 2], sent: &str) {
    let [first, second] = refused;
    for (reply, expected) in [
        (first, Counted::Refused),
        (second, Counted::Refused),
        (Reply::of(500, ""), Counted::Neither),
        (act.done_for("move-the-door", S), Counted::Neither),
        (Reply::closed(), Counted::Neither),
    ] {
        assert_eq!(
            counted_and_said(act, vec![reply]),
            (expected, vec![sent.to_owned()])
        );
    }
}

fn assert_that_the_second_counts_alone(act: Act, word: &str) {
    for (reply, expected) in [
        (refused_with(word, ""), Counted::RestRefused),
        (Reply::of(500, ""), Counted::RestNeither),
    ] {
        let (counted, said) = counted_and_said(act, vec![act.done(), reply]);

        assert_eq!(counted, expected);
        assert_eq!(said.len(), 2, "{said:#?}");
    }
}

#[test]
fn the_server_does_both_of_a_note() {
    assert_eq!(
        counted_and_said(NOTE_WITH_A_BRANCH, both_done(NOTE_WITH_A_BRANCH)),
        (
            Counted::Done,
            vec![
                added_the_branch(THE_BRANCH),
                patched(r#"{"progress":"Half of it"}"#)
            ]
        )
    );
}

#[test]
fn a_branch_beside_another_text() {
    for (values, texts) in [
        (
            &["--branch", "engine:feat/move", "--waits", "a review"],
            r#"{"waits":"a review"}"#,
        ),
        (
            &[
                "--branch",
                "engine:feat/move",
                "--next",
                "Look at the phone",
            ],
            r#"{"next":"Look at the phone"}"#,
        ),
    ] {
        let act = Act { values, ..NOTE };

        assert_eq!(
            counted_and_said(act, both_done(act)),
            (
                Counted::Done,
                vec![added_the_branch(THE_BRANCH), patched(texts)]
            )
        );
    }
}

#[test]
fn the_branch_is_not_written() {
    assert_that_the_first_ends_it(
        NOTE_WITH_A_BRANCH,
        [
            refused_with("branch-taken", ""),
            refused_with("bad-branch", ""),
        ],
        &added_the_branch(THE_BRANCH),
    );
}

#[test]
fn the_texts_are_not_written() {
    assert_that_the_second_counts_alone(NOTE_WITH_A_BRANCH, "not-holder");
}

#[test]
fn the_server_does_both_of_a_release() {
    for (values, text) in [
        (RELEASE_WITH_NEXT.values, r#"{"next":"Look at the phone"}"#),
        (&["--next", ""], r#"{"next":""}"#),
    ] {
        let act = Act {
            values,
            ..RELEASE_WITH_NEXT
        };

        assert_eq!(
            counted_and_said(act, both_done(act)),
            (Counted::Done, vec![patched(text), given_back()])
        );
    }
}

#[test]
fn the_text_is_not_written() {
    assert_that_the_first_ends_it(
        RELEASE_WITH_NEXT,
        [refused_with("not-holder", ""), refused_with("not-held", "")],
        &patched(r#"{"next":"Look at the phone"}"#),
    );
}

#[test]
fn the_work_is_not_given_back() {
    assert_that_the_second_counts_alone(RELEASE_WITH_NEXT, "handed-over");
}

#[test]
fn the_status_204() {
    for reply in [
        RELEASE.done(),
        Reply::whole(answer_with("X-Work: held\r\n", 204, "")),
    ] {
        assert_eq!(counted_after(reply, RELEASE), Counted::Done);
    }
}

#[test]
fn another_status_that_is_no_refusal() {
    for (status, body) in [
        (200, RELEASE.answer_with("").as_str()),
        (200, ""),
        (202, ""),
    ] {
        assert_eq!(
            counted_after(Reply::of(status, body), RELEASE),
            Counted::Neither,
            "{status} {body}"
        );
    }
}
