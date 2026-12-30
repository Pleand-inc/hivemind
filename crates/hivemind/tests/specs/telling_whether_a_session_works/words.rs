#![cfg(test)]

use crate::companions::OpenSession;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{
    ASKING, IDLE, ListedSession, NO_STATE, R, WORKING, listed, listed_with, sign_of,
};

#[test]
fn each_word() {
    for (status, body) in [
        (r#","status":"busy""#, WORKING),
        (r#","status":"waiting""#, ASKING),
        (r#","status":"idle""#, IDLE),
        (r#","status":"resting""#, NO_STATE),
        (r#","status":7"#, NO_STATE),
        ("", NO_STATE),
    ] {
        let mut signs = ListedSession::new().timed();
        let entry = listed_with(status, S, &signs.window.open.process);
        signs.session.agent.keeps_as_the_list(&[entry]);

        assert_eq!(signs.says_at(0), [sign_of(S, body)], "{status}");
    }
}

#[test]
fn other_entries_of_the_list() {
    let mut signs = ListedSession::new().timed();
    let another = OpenSession::new();
    let number = another.process.number;
    signs.session.agent.keeps_as_the_list(&[
        listed("busy", R, &another.process),
        r#"{"id":"7c5dcf5d","state":"done"}"#.to_owned(),
        format!(r#"{{"pid":{number},"status":"busy"}}"#),
        "7".to_owned(),
        listed("idle", S, &signs.window.open.process),
    ]);

    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);
}
