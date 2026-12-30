#![cfg(test)]

use std::fs;

use crate::server::Reply;
use crate::session_on_the_record::S;
use crate::sessions_of_a_work::open_files::texts_under;
use crate::signs_of_a_session::{IDLE, ListedSession, WORKING, sign_of};
use crate::work::KEY;

#[test]
fn the_file_cannot_be_written() {
    let mut signs = ListedSession::new().timed();
    for file in ["listed.json.new", "sign.json.new"] {
        fs::create_dir(signs.session.computer.folder().join(file)).unwrap();
    }
    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);

    signs.is_listed_with("busy");

    assert_eq!(signs.says_at(10), [sign_of(S, WORKING)]);
}

#[test]
fn what_the_file_holds() {
    let refused = ListedSession::answered_with(vec![Reply::of(500, r#"{"error":"unknown path"}"#)]);
    let whose_list_fails = ListedSession::new();
    whose_list_fails
        .session
        .agent
        .lists_with("printf 'Move the button'\nexit 1");

    for listed in [refused, whose_list_fails] {
        let mut signs = listed.timed();
        signs.says_at(0);

        let computer = &signs.session.computer;
        assert!(computer.folder().join("sign.json").exists());
        fs::remove_file(computer.key_file()).unwrap();
        for text in texts_under(&computer.folder()) {
            for unkept in [KEY, "unknown path", "Move the button"] {
                assert!(!text.contains(unkept), "{unkept}: {text}");
            }
        }
    }
}
