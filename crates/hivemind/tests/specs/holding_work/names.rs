#![cfg(test)]

use crate::session_on_the_record::{
    CLAIM, COMPLETE, EACH_THAT_WRITES, S, SessionOnTheRecord, assert_done, assert_holds_each,
    line_of_a_failure,
};
use crate::work::W;

#[test]
fn names() {
    const NAMES: [&str; 3] = ["a", "7-lifts", "-"];
    let session = SessionOnTheRecord::with(NAMES.map(|name| CLAIM.done_for(name, S)).to_vec());

    for name in NAMES {
        assert_done(&session.runs(["claim", "--", name]));
    }

    assert_eq!(
        session.said(),
        NAMES.map(|name| format!(r#"POST /works/{name}/claim {{"session":"{S}"}}"#))
    );
}

#[test]
fn words_that_are_no_name() {
    let session = SessionOnTheRecord::with(Vec::new());
    for act in EACH_THAT_WRITES {
        if act.word == COMPLETE.word {
            continue;
        }
        for word in [
            "",
            "Move",
            "move_it",
            "../settings",
            "a/b",
            "a?b",
            "é",
            "a b",
        ] {
            let line = line_of_a_failure(&session.runs(act.on(word)));

            assert_holds_each(
                &line,
                &["lower-case letters from a to z, digits and hyphens"],
            );
        }
    }
    assert_eq!(session.seen().connections, 0);
}

#[test]
fn the_identifier_of_a_work() {
    let session = SessionOnTheRecord::with(Vec::new());
    for act in EACH_THAT_WRITES {
        if act.word == COMPLETE.word {
            continue;
        }

        let line = line_of_a_failure(&session.runs(act.on(W)));

        assert_holds_each(
            &line,
            &[
                W,
                "is the identifier of a work that was handed over",
                "`hivemind work link`",
                "`hivemind work complete`",
                "`hivemind work fail`",
                "`hivemind work list`",
            ],
        );
    }
    assert_eq!(session.seen().connections, 0);
}
