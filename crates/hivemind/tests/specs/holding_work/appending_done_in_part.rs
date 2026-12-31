#![cfg(test)]

use std::time::Duration;

use crate::appending::{
    Appending, FREE, HELD, OF_LIFTS, OF_NONE, appends, appends_oil_it, claim_done,
    requests_for_a_free_work,
};
use crate::server::Reply;
use crate::session_on_the_record::{
    APPEND, NAME, RELEASE, REQUEST, SessionOnTheRecord, assert_holds_each, line_of_a_refusal,
    refused_with,
};

const WROTE_THE_PARTS: &str = "This command wrote the parts into the work move-the-button.";
const WROTE_NO_PART: &str = "This command wrote no part into the work move-the-button.";
const PARTS_NOT_KNOWN: &str = "It is not known whether this command wrote the parts into the work move-the-button, and this session is not to count on it.";
const HELD_BEFORE: &str =
    "This session held the work before, and this command did not give it back.";
const GIVEN_BACK: &str = "This session does not hold the work, because this command gave it back.";
const NOT_GIVEN_BACK: &str = "This command took the work and did not give it back.";
const HOLD_NOT_KNOWN: &str = "It is not known whether this session still holds the work.";
const RELEASES: &str = "`hivemind work release move-the-button` gives it back";
const LIST: &str = "`hivemind work list` shows who holds it.";
const RUN_AGAIN: &str =
    "The command can be run again with the same words, which writes no part twice.";
const RUN_AGAIN_AFTER_THE_RELEASE: &str = "The command can be run again with the same words after the release, which writes no part twice.";

fn why_after(act: &[String], word: &str) -> String {
    let session = SessionOnTheRecord::with(vec![refused_with(word, "")]);
    line_of_a_refusal(&session.runs(act))
        .strip_prefix("This command wrote nothing for the work move-the-button. ")
        .unwrap()
        .to_owned()
}

fn ends_with(parts: Reply, release: Reply) -> Appending {
    appends_oil_it(vec![FREE.reply(), claim_done(""), parts, release])
}

#[test]
fn the_parts_are_refused() {
    let appending = ends_with(refused_with("bad-request", ""), RELEASE.done());

    assert_eq!(
        appending.line(),
        format!(
            "{WROTE_NO_PART} {} {GIVEN_BACK}",
            why_after(&REQUEST.words(), "bad-request")
        )
    );
    assert_eq!(appending.said, requests_for_a_free_work());
}

#[test]
fn the_parts_are_refused_for_another_reason() {
    for word in ["not-held", "done", "missing"] {
        let appending = ends_with(refused_with(word, ""), RELEASE.done());

        assert_eq!(
            appending.line(),
            format!(
                "{WROTE_NO_PART} {} {GIVEN_BACK}",
                why_after(&REQUEST.words(), word)
            )
        );
    }
}

#[test]
fn the_parts_of_a_work_that_this_session_holds_are_refused() {
    for (word, beside, why) in [
        ("bad-request", "", "The record does not take this request"),
        (
            "not-holder",
            r#","holder":{"session":"0a1b2c3d"}"#,
            "Another session holds the work, 0a1b2c3d.",
        ),
    ] {
        let appending = appends_oil_it(vec![
            HELD.reply(),
            claim_done(""),
            refused_with(word, beside),
        ]);

        assert_holds_each(&appending.line(), &[WROTE_NO_PART, why, HELD_BEFORE]);
    }
}

#[test]
fn the_parts_have_no_clear_answer() {
    for (reply, happened) in [
        (Reply::of(500, ""), "500"),
        (Reply::closed(), "no answer"),
        (claim_done(""), "a part of the request"),
    ] {
        let appending = ends_with(reply, RELEASE.done());

        let line = appending.line();
        assert_holds_each(&line, &[happened]);
        assert!(
            line.ends_with(&format!(" {PARTS_NOT_KNOWN} {GIVEN_BACK} {RUN_AGAIN}")),
            "{line}"
        );
    }
}

#[test]
fn the_work_is_not_given_back() {
    for (reply, what_became_of_the_hold) in [
        (Reply::of(500, ""), ["500", HOLD_NOT_KNOWN]),
        (Reply::closed(), ["no answer", HOLD_NOT_KNOWN]),
        (
            refused_with("busy", ""),
            [NOT_GIVEN_BACK, "The server refused it with the word busy."],
        ),
    ] {
        let appending = ends_with(APPEND.done(), reply);

        let line = appending.line();
        assert_holds_each(&line, &[WROTE_THE_PARTS, RELEASES, LIST]);
        assert_holds_each(&line, &what_became_of_the_hold);
        assert!(!line.contains("run again"), "{line}");
    }
}

#[test]
fn a_work_that_no_release_gives_back() {
    for word in ["handed-over", "session-of-another-computer"] {
        let appending = ends_with(APPEND.done(), refused_with(word, ""));

        assert_eq!(
            appending.line(),
            format!(
                "{WROTE_THE_PARTS} {NOT_GIVEN_BACK} {} {LIST}",
                why_after(&RELEASE.words(), word)
            )
        );
    }
}

#[test]
fn parts_that_were_there_and_a_work_that_is_not_given_back() {
    let words = ["append", NAME, "--part", "Left"].map(str::to_owned);

    let appending = appends(
        vec![FREE.reply(), claim_done(""), Reply::of(500, "")],
        &words,
    );

    assert_holds_each(
        &appending.line(),
        &[
            "The work move-the-button had the parts already.",
            HOLD_NOT_KNOWN,
            RELEASES,
        ],
    );
}

#[test]
fn neither_the_parts_nor_the_release_has_a_clear_answer() {
    const IN_LIFTS: &[&str] = &["--organization", "Lifts & Sons"];
    const RELEASE_IN_LIFTS: &str =
        "`hivemind work release move-the-button --organization 'Lifts & Sons'`";
    for (replies, options, told) in [
        (
            [Reply::closed(), Reply::closed()],
            IN_LIFTS,
            [
                PARTS_NOT_KNOWN,
                HOLD_NOT_KNOWN,
                RELEASE_IN_LIFTS,
                RUN_AGAIN_AFTER_THE_RELEASE,
            ],
        ),
        (
            [Reply::of(500, ""), refused_with("busy", "")],
            IN_LIFTS,
            [
                PARTS_NOT_KNOWN,
                NOT_GIVEN_BACK,
                RELEASE_IN_LIFTS,
                RUN_AGAIN_AFTER_THE_RELEASE,
            ],
        ),
        (
            [refused_with("bad-request", ""), Reply::of(500, "")],
            IN_LIFTS,
            [WROTE_NO_PART, HOLD_NOT_KNOWN, RELEASE_IN_LIFTS, LIST],
        ),
        (
            [Reply::closed(), Reply::closed()],
            &["--without-organization"],
            [
                PARTS_NOT_KNOWN,
                HOLD_NOT_KNOWN,
                "`hivemind work release move-the-button --without-organization`",
                RUN_AGAIN_AFTER_THE_RELEASE,
            ],
        ),
    ] {
        let place = if options == IN_LIFTS {
            OF_LIFTS
        } else {
            OF_NONE
        };

        let appending = appends(
            [vec![FREE.reply(), claim_done(place)], replies.to_vec()].concat(),
            &APPEND.words_with(options),
        );

        let line = appending.line();
        assert_holds_each(&line, &told);
        assert_eq!(
            line.contains("run again"),
            told.contains(&RUN_AGAIN_AFTER_THE_RELEASE),
            "{line}"
        );
    }
}

#[test]
fn a_server_that_is_silent() {
    let appending = ends_with(Reply::silence(), Reply::silence());

    assert_holds_each(
        &appending.line(),
        &["within 10 seconds", PARTS_NOT_KNOWN, HOLD_NOT_KNOWN],
    );
    assert!(
        appending.ran.lasted < Duration::from_secs(24),
        "{:?}",
        appending.ran.lasted
    );
}
