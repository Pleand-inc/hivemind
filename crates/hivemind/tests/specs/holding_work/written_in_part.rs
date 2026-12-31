#![cfg(test)]

use std::thread;
use std::time::Duration;

use hivemind::process::Process;

use crate::server::Reply;
use crate::session_on_the_record::{
    Act, NAME, NOTE_WITH_A_BRANCH, RELEASE_WITH_NEXT, SESSION_OF_W, SessionOnTheRecord,
    WROTE_THE_BRANCH, WROTE_WHAT_COMES_NEXT, assert_done, assert_holds_each, both_done,
    line_of_a_failure, refused_with,
};
use crate::work::W;

const RUN_AGAIN: &str = "The command can be run again with the same words.";

fn line_when_the_second_is_refused_with(act: Act, word: &str, beside: &str) -> String {
    let session = SessionOnTheRecord::with(vec![act.done(), refused_with(word, beside)]);
    line_of_a_failure(&session.runs(act.words()))
}

fn line_of_a_rest_that_was_refused(act: Act, why: &str) -> String {
    let what_became_of_it = if act.word == RELEASE_WITH_NEXT.word {
        format!("{WROTE_WHAT_COMES_NEXT}, and did not give the work back.")
    } else {
        format!("{WROTE_THE_BRANCH}, and not the rest of the note.")
    };
    format!("{what_became_of_it} {why} {RUN_AGAIN}")
}

#[test]
fn the_rest_of_a_note_is_refused() {
    assert_eq!(
        line_when_the_second_is_refused_with(
            NOTE_WITH_A_BRANCH,
            "not-holder",
            r#","holder":{"session":"0a1b2c3d"}"#
        ),
        line_of_a_rest_that_was_refused(
            NOTE_WITH_A_BRANCH,
            "Another session holds the work, 0a1b2c3d. This session does not hold it."
        )
    );
}

#[test]
fn a_work_is_not_given_back() {
    let session = SessionOnTheRecord::with(vec![
        RELEASE_WITH_NEXT.done_for(NAME, W),
        refused_with("handed-over", ""),
    ]);
    session.computer.holds_a_session_of(
        W,
        Process {
            number: 1,
            began: 1,
            boot: None,
        },
    );

    let line = line_of_a_failure(&session.runs_in(SESSION_OF_W, RELEASE_WITH_NEXT.words()));

    assert_holds_each(
        &line,
        &[
            &format!("{WROTE_WHAT_COMES_NEXT}, and did not give the work back."),
            "was handed over to this session",
            &format!("`hivemind work complete {W}`"),
            &format!("`hivemind work fail {W}`"),
            RUN_AGAIN,
        ],
    );
    assert!(!line.contains("wrote nothing"), "{line}");
}

#[test]
fn other_reasons_for_the_rest() {
    for (act, word, why) in [
        (
            NOTE_WITH_A_BRANCH,
            "not-held",
            "No session holds the work. `hivemind work claim` takes it.",
        ),
        (NOTE_WITH_A_BRANCH, "done", "The work is done."),
        (
            NOTE_WITH_A_BRANCH,
            "missing",
            "No work of this name was found.",
        ),
        (
            RELEASE_WITH_NEXT,
            "missing",
            "No work of this name was found.",
        ),
        (
            RELEASE_WITH_NEXT,
            "session-of-another-computer",
            "The record ties this session to another computer.",
        ),
    ] {
        let line = line_when_the_second_is_refused_with(act, word, "");
        let (begin, end) = line_of_a_rest_that_was_refused(act, why)
            .split_once(why)
            .map(|(begin, end)| (format!("{begin}{why}"), end.to_owned()))
            .unwrap();

        assert!(line.starts_with(&begin), "{line}");
        assert!(line.ends_with(&end), "{line}");
    }
}

fn line_of_a_rest_that_is_not_known(act: Act) -> String {
    let (wrote, not_known) = if act.word == RELEASE_WITH_NEXT.word {
        (
            WROTE_WHAT_COMES_NEXT,
            "whether this session still holds the work, and it is not to count on it",
        )
    } else {
        (
            WROTE_THE_BRANCH,
            "whether the rest of the note was written, and this session is not to count on it",
        )
    };
    format!(
        " {wrote} before that. It is not known {not_known}. hivemind keeps nothing of `hivemind work {} move-the-button` for later. The command can be run again with the same words, and `hivemind work list` shows who holds the work.",
        act.word
    )
}

#[test]
fn the_rest_has_no_clear_answer() {
    thread::scope(|scope| {
        for act in [NOTE_WITH_A_BRANCH, RELEASE_WITH_NEXT] {
            for (reply, happened) in [
                (Reply::closed(), "The server gave no answer"),
                (
                    Reply::silence(),
                    "The server gave no answer within 10 seconds.",
                ),
                (
                    Reply::of(500, ""),
                    "The server answered with the status 500.",
                ),
                (
                    Reply::of(404, "<html>"),
                    "The server answered with the status 404.",
                ),
            ] {
                scope.spawn(move || {
                    let session = SessionOnTheRecord::with(vec![act.done(), reply]);

                    let ran = session.runs(act.words());

                    let line = line_of_a_failure(&ran);
                    assert!(line.starts_with(happened), "{line}");
                    assert!(
                        line.ends_with(&line_of_a_rest_that_is_not_known(act)),
                        "{line}"
                    );
                    assert!(ran.lasted < Duration::from_secs(12), "{:?}", ran.lasted);
                });
            }
        }
    });
}

#[test]
fn the_command_is_run_again() {
    for act in [NOTE_WITH_A_BRANCH, RELEASE_WITH_NEXT] {
        let replies = [vec![act.done(), Reply::of(500, "")], both_done(act)].concat();
        let session = SessionOnTheRecord::with(replies);

        line_of_a_failure(&session.runs(act.words()));
        assert_done(&session.runs(act.words()));

        let said = session.said();
        assert_eq!(said.len(), 4);
        assert_eq!(said[..2], said[2..]);
    }
}
