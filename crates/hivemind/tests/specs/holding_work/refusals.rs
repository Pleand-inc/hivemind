#![cfg(test)]

use hivemind::process::Process;

use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, EACH_THAT_WRITES, NOTE, NOTE_WITH_A_BRANCH, ON_A_REQUEST, OPEN,
    OPEN_FOR_A_PERSON, RELEASE, RELEASE_WITH_NEXT, REQUEST, START, SessionOnTheRecord, TAKING_OVER,
    TICK, UNTICK, assert_holds_each, line_of_a_refusal, refusal, refused_with,
};
use crate::work::W;

const HOLDER: &str = r#","holder":{"session":"0a1b2c3d","computer":"ada-laptop","state":"silent","workedAt":"2026-12-29T10:15:00Z"}"#;
const TOLD_HOLDER: &str = "0a1b2c3d on ada-laptop, silent, last worked 2026-12-29T10:15:00Z";
const IS_THERE: &str = "A work of this name is there";
const HELD_BY_ANOTHER: &str = "Another session holds the work";
const NOT_HELD_BY_THIS_ONE: &str = "This session does not hold it";
const HAS_THE_BRANCH: &str = "Another work has the branch";
const EACH_PLACE: [&str; 2] = ["`--organization`", "`--without-organization`"];
const OPEN_OF_X: Act = Act {
    values: &["--what", "x"],
    ..OPEN
};

fn line_of(words: &[String], word: &str, beside: &str) -> String {
    let session = SessionOnTheRecord::with(vec![refused_with(word, beside)]);
    line_of_a_refusal(&session.runs(words))
}

fn line_after(act: Act, word: &str, beside: &str) -> String {
    line_of(&act.words(), word, beside)
}

#[test]
fn each_refusal() {
    for (act, word, beside, parts) in [
        (
            START,
            "exists",
            HOLDER,
            &[IS_THERE, "`hivemind work claim`", TOLD_HOLDER][..],
        ),
        (
            CLAIM,
            "held",
            HOLDER,
            &[HELD_BY_ANOTHER, NOT_HELD_BY_THIS_ONE, TOLD_HOLDER],
        ),
        (CLAIM, "done", "", &["The work is done"]),
        (
            CLAIM,
            "missing",
            "",
            &[
                "No work of this name was found",
                "`hivemind work start`",
                "`hivemind work list`",
                EACH_PLACE[0],
                EACH_PLACE[1],
            ],
        ),
        (
            NOTE,
            "not-holder",
            HOLDER,
            &[HELD_BY_ANOTHER, NOT_HELD_BY_THIS_ONE, TOLD_HOLDER],
        ),
        (
            NOTE,
            "not-held",
            "",
            &["No session holds the work", "`hivemind work claim`"],
        ),
        (
            NOTE,
            "branch-taken",
            r#","work":"paint-the-door""#,
            &[HAS_THE_BRANCH, "paint-the-door"],
        ),
        (
            RELEASE,
            "no-place-for-works",
            "",
            &["The server refused it", "no-place-for-works"],
        ),
    ] {
        assert_holds_each(&line_after(act, word, beside), parts);
    }
}

#[test]
fn the_message_of_a_refusal() {
    const MESSAGE: &str = "Ask at the desk.";
    for (act, word, part) in [
        (CLAIM, "held", HELD_BY_ANOTHER),
        (START, "no-place-for-works", "The server refused it"),
    ] {
        assert!(refusal(word, "").contains(MESSAGE));

        let line = line_after(act, word, "");

        assert_holds_each(&line, &[part]);
        assert!(!line.contains(MESSAGE), "{line}");
    }
}

#[test]
fn the_first_of_two_requests_is_refused() {
    for (act, word, part) in [
        (NOTE_WITH_A_BRANCH, "branch-taken", HAS_THE_BRANCH),
        (RELEASE_WITH_NEXT, "not-holder", HELD_BY_ANOTHER),
    ] {
        let session = SessionOnTheRecord::with(vec![refused_with(word, "")]);

        let line = line_of_a_refusal(&session.runs(act.words()));

        assert_holds_each(&line, &[part]);
        assert_eq!(session.said().len(), 1);
    }
}

#[test]
fn a_refusal_without_its_holder() {
    for (act, word, whole) in [
        (
            START,
            "exists",
            "A work of this name is there. `hivemind work claim` takes one that nobody holds.",
        ),
        (
            CLAIM,
            "held",
            "Another session holds the work. This session does not hold it. When a person asked in this session to take it over, by the name of the work, `--said` takes it over with these words.",
        ),
        (NOTE, "branch-taken", "Another work has the branch."),
    ] {
        let line = line_after(act, word, "");

        assert!(line.ends_with(whole), "{line}");
    }
}

#[test]
fn the_person_of_a_holder_in_a_refusal() {
    const BEN: &str = r#","holder":{"session":"9f8e7d6c","computer":"ben-desk","person":"Ben Lee","state":"alive"}"#;
    for (act, word) in [(START, "exists"), (CLAIM, "held"), (NOTE, "not-holder")] {
        assert_holds_each(
            &line_after(act, word, BEN),
            &["9f8e7d6c of Ben Lee on ben-desk, alive"],
        );
    }
}

#[test]
fn a_person_that_the_server_does_not_know() {
    for options in [&[][..], &["--organization", "Acme"]] {
        let words = OPEN_OF_X.words_with(&[&["--for", "Ada Park"], options].concat());

        assert_holds_each(
            &line_of(&words, "unknown-person", ""),
            &[
                "The server knows no such person in the place that this command goes to: Ada Park. `--organization` or `--without-organization` names another place.",
            ],
        );
    }
}

#[test]
fn more_than_one_person_of_a_name() {
    const NAMES_SEVERAL: &str =
        "Ada names more than one person there. `--for` takes a text that names one";
    for (persons, end) in [
        (
            r#","persons":["Ada Park","ada-2"]"#,
            ": --for 'Ada Park' or --for ada-2.",
        ),
        ("", "."),
    ] {
        let line = line_after(OPEN_FOR_A_PERSON, "ambiguous-person", persons);

        assert!(line.ends_with(&format!("{NAMES_SEVERAL}{end}")), "{line}");
    }
}

#[test]
fn a_person_of_white_space_alone() {
    const NOT_TAKEN: &str = "The record does not take this request: the request or a part is white space alone, one part stands twice, or the work would have parts without a request.";
    for (options, end) in [
        (
            &["--for", " "][..],
            " The text of `--for` can be white space alone too.",
        ),
        (&[], ""),
    ] {
        let line = line_of(&OPEN_OF_X.words_with(options), "bad-request", "");

        assert!(line.ends_with(&format!("{NOT_TAKEN}{end}")), "{line}");
    }
}

#[test]
fn a_request_and_a_number_that_the_record_does_not_take() {
    for act in [START, OPEN, REQUEST] {
        assert_holds_each(
            &line_after(act, "bad-request", ""),
            &[
                "The record does not take this request: the request or a part is white space alone, one part stands twice, or the work would have parts without a request.",
            ],
        );
    }
    for act in [TICK, UNTICK] {
        let seventh = Act {
            values: &["7"],
            ..act
        };

        assert_holds_each(
            &line_after(seventh, "no-part", ""),
            &[
                "The work has no part with the number 7.",
                "`hivemind work list` shows the parts with their numbers",
            ],
        );
    }
}

#[test]
fn the_commands_on_a_request_at_a_work_that_the_session_does_not_hold() {
    for act in ON_A_REQUEST {
        for (word, beside, parts) in [
            (
                "not-holder",
                r#","holder":{"session":"0a1b2c3d"}"#,
                &[HELD_BY_ANOTHER, NOT_HELD_BY_THIS_ONE, "0a1b2c3d"][..],
            ),
            ("not-held", "", &["No session holds the work"]),
            ("done", "", &["The work is done"]),
            ("missing", "", &["No work of this name was found"]),
        ] {
            assert_holds_each(&line_after(act, word, beside), parts);
        }
    }
}

#[test]
fn a_work_that_another_session_holds() {
    const NAMED: &str = "Another session holds the work, 0a1b2c3d. This session does not hold it.";
    const TAKES_OVER: &str = "When a person asked in this session to take it over, by the name of the work, `--said` takes it over with these words.";
    const NOT_TAKEN_OVER: &str = "The server did not take it over for the words of --said.";
    let after = |act: Act, word: &str| line_after(act, word, r#","holder":{"session":"0a1b2c3d"}"#);

    for (act, whole) in [
        (CLAIM, format!("{NAMED} {TAKES_OVER}")),
        (TAKING_OVER, format!("{NAMED} {NOT_TAKEN_OVER}")),
    ] {
        let line = after(act, "held");

        assert!(line.ends_with(&whole), "{line}");
    }
    for (act, word) in [(NOTE, "not-holder"), (CLAIM, "not-holder"), (START, "held")] {
        let line = after(act, word);

        assert!(line.ends_with(NAMED), "{line}");
    }
}

#[test]
fn words_without_the_name_of_the_work() {
    for word in ["name-not-said", "no-words"] {
        let line = line_of(&CLAIM.words_with(&["--said", "take over"]), word, "");

        assert_holds_each(
            &line,
            &[
                "Another session holds the work, and the words of --said do not hold its name.",
                "A person asks for it in this session by the name move-the-button.",
            ],
        );
    }
}

#[test]
fn a_work_that_was_handed_over() {
    const SESSION: &str = "7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55";
    let session = SessionOnTheRecord::with(vec![refused_with("handed-over", "")]);
    session.computer.holds_a_session_of(
        W,
        Process {
            number: 1,
            began: 1,
            boot: None,
        },
    );

    let line = line_of_a_refusal(&session.runs_in(SESSION, COMPLETE.words()));

    assert_holds_each(
        &line,
        &[
            "was handed over to this session",
            &format!("`hivemind work complete {W}`"),
            &format!("`hivemind work fail {W}`"),
        ],
    );
}

#[test]
fn a_session_that_the_record_ties_to_another_computer() {
    for act in EACH_THAT_WRITES {
        let line = line_after(act, "session-of-another-computer", "");

        assert_holds_each(&line, &["The record ties this session to another computer"]);
    }
}

#[test]
fn refusals_that_speak_of_an_organization() {
    const NO_SUCH: &str = "The server knows no such organization of this person";
    const OF_ACME: [&str; 2] = ["--organization", "Acme"];
    for (act, options, word, beside, parts) in [
        (
            START,
            &OF_ACME[..],
            "unknown-organization",
            "",
            &[NO_SUCH, "Acme"][..],
        ),
        (
            START,
            &OF_ACME,
            "ambiguous-organization",
            r#","organizations":["org-1","org-2"]"#,
            &[
                "More than one organization of this person has this name",
                "`--organization` takes the identifier",
                "org-1",
                "org-2",
            ],
        ),
        (
            CLAIM,
            &[],
            "unknown-organization",
            "",
            &[NO_SUCH, "when none is named", EACH_PLACE[0], EACH_PLACE[1]],
        ),
        (
            CLAIM,
            &[],
            "missing",
            "",
            &[EACH_PLACE[0], EACH_PLACE[1], "`hivemind work list`"],
        ),
        (
            COMPLETE,
            &[],
            "held-twice",
            r#","organizations":["Acme",null]"#,
            &[
                "holds a work of this name in more than one place",
                "--organization Acme",
                "--without-organization",
            ],
        ),
    ] {
        let line = line_of(&act.words_with(options), word, beside);

        assert_holds_each(&line, parts);
    }
}

#[test]
fn an_organization_whose_name_is_no_word_of_a_shell() {
    let line = line_after(
        COMPLETE,
        "held-twice",
        r#","organizations":["Lifts & Sons","Ada's; $(date)"]"#,
    );

    assert_holds_each(
        &line,
        &[
            "--organization 'Lifts & Sons'",
            r"--organization 'Ada'\''s; $(date)'",
        ],
    );
}

#[test]
fn an_organization_whose_name_is_one_word_of_a_shell() {
    let line = line_after(COMPLETE, "held-twice", r#","organizations":["Org-1_b.2"]"#);

    assert_holds_each(&line, &["--organization Org-1_b.2"]);
}

#[test]
fn refusals_that_name_no_organization() {
    assert_holds_each(
        &line_of(
            &START.words_with(&["--organization", "Acme"]),
            "ambiguous-organization",
            "",
        ),
        &[
            "More than one organization of this person has this name",
            "`--organization` takes the identifier of one.",
        ],
    );
    assert_holds_each(
        &line_after(RELEASE, "held-twice", ""),
        &[
            "holds a work of this name in more than one place",
            "`--organization` or `--without-organization` has to name one.",
        ],
    );
}
