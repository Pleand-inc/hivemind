#![cfg(test)]

use crate::server::Reply;
use crate::session_on_the_record::{
    NOT_HELD, RELEASE, RELEASE_WITH_NEXT, SessionOnTheRecord, assert_done, both_done,
};

fn output_after(replies: Vec<Reply>, words: &[String]) -> String {
    let ran = SessionOnTheRecord::with(replies).runs(words);
    assert_done(&ran);
    ran.output
}

#[test]
fn a_work_that_is_given_back_or_was_not_held() {
    assert_eq!(
        output_after(vec![RELEASE.done()], &RELEASE.words()),
        NOT_HELD
    );
    assert_eq!(
        output_after(both_done(RELEASE_WITH_NEXT), &RELEASE_WITH_NEXT.words()),
        NOT_HELD
    );
}

#[test]
fn the_place_that_the_command_named() {
    for (options, place) in [
        (
            &["--organization", "Lifts & Sons"][..],
            "of the organization Lifts & Sons",
        ),
        (&["--without-organization"], "without an organization"),
    ] {
        assert_eq!(
            output_after(vec![RELEASE.done()], &RELEASE.words_with(options)),
            format!("This session does not hold the work move-the-button {place}.\n")
        );
    }
}
