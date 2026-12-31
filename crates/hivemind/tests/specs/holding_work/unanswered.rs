#![cfg(test)]

use std::thread;
use std::time::Duration;

use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, EACH_THAT_WRITES, NAME, NOT_HELD, NOTE_WITH_A_BRANCH, ON_A_REQUEST, OPEN, RELEASE,
    RELEASE_WITH_NEXT, SessionOnTheRecord, WROTE_WHAT_COMES_NEXT, assert_done, assert_holds_each,
    line_of_a_failure, line_of_a_refusal, refused_with,
};

const NOT_TO_COUNT_ON: [&str; 5] = [
    NAME,
    "It is not known whether the record was written",
    "this session is not to count on it",
    "can be run again with the same words",
    "`hivemind work list` shows who holds the work",
];

fn assert_nothing_is_known_after(session: &SessionOnTheRecord, happened: &str) {
    let ran = session.runs(CLAIM.words());

    let line = line_of_a_failure(&ran);
    assert_holds_each(&line, &NOT_TO_COUNT_ON);
    assert_holds_each(&line, &["`hivemind work claim move-the-button`", happened]);
    assert!(ran.lasted < Duration::from_secs(12), "{:?}", ran.lasted);
}

#[test]
fn each_kind_of_failure() {
    let of_another_session = CLAIM.done_for(NAME, "0a1b2c3d-ce5c-4a33-83f4-94fa9bf3be6f");
    assert_nothing_is_known_after(&SessionOnTheRecord::that_reaches_no_server(), "no answer");
    thread::scope(|scope| {
        for (reply, happened) in [
            (Reply::closed(), "no answer"),
            (Reply::silence(), "within 10 seconds"),
            (Reply::of(401, ""), "401"),
            (Reply::of(404, ""), "404"),
            (Reply::of(500, ""), "500"),
            (Reply::of(200, "no JSON"), "is no JSON"),
            (of_another_session, "its session"),
        ] {
            scope.spawn(move || {
                assert_nothing_is_known_after(&SessionOnTheRecord::with(vec![reply]), happened);
            });
        }
    });
}

#[test]
fn each_command_without_an_answer() {
    for act in EACH_THAT_WRITES {
        let session = SessionOnTheRecord::with(vec![Reply::closed()]);

        let line = line_of_a_failure(&session.runs(act.words()));

        assert_holds_each(&line, &NOT_TO_COUNT_ON);
        assert_holds_each(
            &line,
            &[
                "no answer",
                &format!(
                    "hivemind keeps nothing of `hivemind work {} move-the-button` for later",
                    act.word
                ),
            ],
        );
    }
}

#[test]
fn a_server_that_knows_no_request_of_a_work() {
    for act in ON_A_REQUEST {
        let session = SessionOnTheRecord::with(vec![Reply::of(404, "")]);

        let line = line_of_a_failure(&session.runs(act.words()));

        assert_holds_each(&line, &NOT_TO_COUNT_ON);
    }
}

#[test]
fn the_command_is_run_again() {
    let session = SessionOnTheRecord::with(vec![Reply::closed(), CLAIM.done()]);

    line_of_a_failure(&session.runs(CLAIM.words()));
    let again = session.runs(CLAIM.words());

    assert_done(&again);
    assert!(again.output.starts_with("Held by this session:\n"));
}

#[test]
fn a_command_that_finds_what_it_wrote_before() {
    let run_twice = |act: Act, again: Reply| {
        let session = SessionOnTheRecord::with(vec![Reply::closed(), again]);
        let first = line_of_a_failure(&session.runs(act.words()));
        assert_holds_each(&first, &NOT_TO_COUNT_ON);
        session.runs(act.words())
    };

    let opened = line_of_a_refusal(&run_twice(OPEN, refused_with("exists", "")));
    let released = run_twice(RELEASE, RELEASE.done());

    assert_holds_each(&opened, &["A work of this name is there"]);
    assert_done(&released);
    assert_eq!(released.output, NOT_HELD);
}

#[test]
fn a_release_with_what_comes_next_that_finds_what_it_wrote_before() {
    let session = SessionOnTheRecord::with(vec![
        RELEASE_WITH_NEXT.done(),
        Reply::closed(),
        refused_with("not-held", ""),
    ]);

    let first = line_of_a_failure(&session.runs(RELEASE_WITH_NEXT.words()));
    let second = line_of_a_refusal(&session.runs(RELEASE_WITH_NEXT.words()));

    assert_holds_each(
        &first,
        &[
            WROTE_WHAT_COMES_NEXT,
            "It is not known whether this session still holds the work",
        ],
    );
    assert_holds_each(&second, &["No session holds the work"]);
}

#[test]
fn the_first_of_two_requests_without_a_clear_answer() {
    for act in [NOTE_WITH_A_BRANCH, RELEASE_WITH_NEXT] {
        let session = SessionOnTheRecord::with(vec![Reply::of(500, "")]);

        let line = line_of_a_failure(&session.runs(act.words()));

        assert_holds_each(&line, &NOT_TO_COUNT_ON);
        assert!(!line.contains("This command wrote"), "{line}");
        assert_eq!(session.said().len(), 1);
    }
}
