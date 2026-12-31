#![cfg(test)]

use crate::appending::{FREE, HELD, appends, appends_oil_it, requests_for_a_free_work, the_list};
use crate::server::Reply;
use crate::session_on_the_record::{
    APPEND, CLAIM, SessionOnTheRecord, assert_holds_each, line_of_a_failure, line_of_a_refusal,
    refusal, refused_with,
};

const WROTE_NOTHING: &str = "This command wrote nothing for the work move-the-button.";
const RUN_AGAIN: &str = "The command can be run again with the same words.";
const RELEASE_GIVES_IT_BACK: &str = "`hivemind work release move-the-button` gives it back, and the command can be run again after that.";

fn assert_that_the_works_are_not_read(session: SessionOnTheRecord, happened: &str) {
    let line = line_of_a_failure(&session.runs(APPEND.words()));

    assert_holds_each(
        &line,
        &[
            happened,
            WROTE_NOTHING,
            "it is not known whether this session holds the work",
            RUN_AGAIN,
        ],
    );
    let said = session.said();
    assert!(said.iter().all(|said| *said == the_list()), "{said:?}");
    assert!(said.len() < 2, "{said:?}");
}

#[test]
fn the_works_are_not_read() {
    assert_that_the_works_are_not_read(SessionOnTheRecord::that_reaches_no_server(), "no answer");
    for (reply, happened) in [
        (Reply::closed(), "no answer"),
        (Reply::of(500, ""), "500"),
        (Reply::of(200, "{}"), "another form"),
        (Reply::of(404, &refusal("no-record", "")), "record"),
    ] {
        assert_that_the_works_are_not_read(SessionOnTheRecord::with(vec![reply]), happened);
    }
}

#[test]
fn a_work_that_another_session_holds() {
    for (holder, told) in [
        (
            r#","holder":{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive"}"#,
            "Another session holds the work, 0a1b2c3d on ada-laptop, alive.",
        ),
        ("", "Another session holds the work."),
    ] {
        let appending = appends_oil_it(vec![FREE.reply(), refused_with("held", holder)]);

        let line = appending.line();
        assert_holds_each(
            &line,
            &[
                WROTE_NOTHING,
                told,
                "This session does not hold it.",
                "The command can be run again when no session holds the work, which `hivemind work list` shows.",
            ],
        );
        assert!(!line.contains("--said"), "{line}");
        assert_eq!(appending.said, requests_for_a_free_work()[..2]);
    }
}

#[test]
fn a_work_that_is_not_there_or_done() {
    for (word, options) in [
        ("missing", &[][..]),
        ("done", &[]),
        ("session-of-another-computer", &[]),
        ("busy", &[]),
        ("unknown-organization", &["--organization", "Acme"]),
        ("ambiguous-organization", &["--organization", "Acme"]),
    ] {
        let claim = SessionOnTheRecord::with(vec![refused_with(word, "")]);
        let line_of_the_claim = line_of_a_refusal(&claim.runs(CLAIM.words_with(options)));

        let appending = appends(
            vec![FREE.reply(), refused_with(word, "")],
            &APPEND.words_with(options),
        );

        assert_eq!(appending.line(), line_of_the_claim);
        assert_eq!(appending.said.len(), 2);
    }
}

#[test]
fn a_claim_without_a_clear_answer() {
    for (reply, happened) in [(Reply::of(500, ""), "500"), (Reply::closed(), "no answer")] {
        let appending = appends_oil_it(vec![FREE.reply(), reply]);

        assert_holds_each(
            &appending.line(),
            &[
                happened,
                WROTE_NOTHING,
                "It is not known whether this session holds the work now, and this session is not to count on it.",
                RELEASE_GIVES_IT_BACK,
                "`hivemind work list` shows who holds the work.",
            ],
        );
        assert_eq!(appending.said, requests_for_a_free_work()[..2]);
    }
}

#[test]
fn a_claim_for_an_organization_without_a_clear_answer() {
    for (options, release) in [
        (
            &["--organization", "Lifts & Sons"][..],
            "`hivemind work release move-the-button --organization 'Lifts & Sons'`",
        ),
        (
            &["--without-organization"],
            "`hivemind work release move-the-button --without-organization`",
        ),
    ] {
        let appending = appends(
            vec![FREE.reply(), Reply::of(500, "")],
            &APPEND.words_with(options),
        );

        assert_holds_each(&appending.line(), &[release]);
    }
}

#[test]
fn a_claim_of_a_held_work_without_a_clear_answer() {
    let appending = appends_oil_it(vec![HELD.reply(), Reply::of(500, "")]);

    let line = appending.line();
    assert_holds_each(
        &line,
        &[
            "500",
            WROTE_NOTHING,
            "This session held the work before, and this command did not give it back.",
            RUN_AGAIN,
        ],
    );
    assert!(!line.contains("hivemind work release"), "{line}");
}
