#![cfg(test)]

use std::fs;

use super::{
    STARTUP, THE_KEY_IS_NOT_TAKEN, cause_told_by, no_record_at_the_address_in, said_after,
};
use crate::requests_to_the_server::redirects::redirect;
use crate::server::{Reply, answer_with};
use crate::telling_a_session_its_works::Start;
use crate::work::KEY;

const ANOTHER_KEY: &str = "k-77b2";

fn assert_that_the_notice_holds_none_of(start: &Start, values: &[&str]) {
    let line = said_after(STARTUP, &mut start.hook())
        .to_the_person
        .unwrap();

    for value in values {
        assert!(!line.contains(value), "{value}: {line}");
    }
}

#[test]
fn a_key_and_an_address() {
    let elsewhere = format!("https://elsewhere.example/{KEY}");
    for reply in [Reply::of(401, KEY), redirect(307, &elsewhere)] {
        let start = Start::of_a_computer_that_takes_no_work();
        start.is_answered_by(reply);
        let address = start.session.server.address();
        start.reaches(&format!("{address}/s3cret-path"));
        let host = address.strip_prefix("http://").unwrap();

        assert_that_the_notice_holds_none_of(
            &start,
            &[KEY, host, "s3cret-path", "elsewhere.example"],
        );
    }
}

#[test]
fn words_of_the_server() {
    let answered_with = |status| {
        let start = Start::of_a_computer_that_takes_no_work();
        start.is_answered_by(Reply::whole(answer_with(
            "WWW-Authenticate: Bearer realm=\"realm-9c2\"\r\nRetry-After: 4711\r\n",
            status,
            r#"{"error":"ask-the-keeper"}"#,
        )));
        start
    };

    let refused = answered_with(401);
    assert_eq!(cause_told_by(&mut refused.hook()), THE_KEY_IS_NOT_TAKEN);

    let without_a_record = answered_with(404);
    assert_eq!(
        cause_told_by(&mut without_a_record.hook()),
        no_record_at_the_address_in(&without_a_record.settings_file(), 404)
    );
}

#[test]
fn values_in_files_that_cannot_be_used() {
    let start = Start::of_a_computer_that_takes_no_work();
    let computer = &start.session.computer;
    let values = [KEY, ANOTHER_KEY, "work.example"];

    fs::write(computer.key_file(), format!("{KEY} {ANOTHER_KEY}")).unwrap();
    assert_that_the_notice_holds_none_of(&start, &values);

    for settings in [
        format!("{KEY:?}"),
        format!(r#"{{"server":"https://ada:{KEY}@work.example","folder":"/"}}"#),
    ] {
        fs::write(computer.settings_file(), settings).unwrap();
        assert_that_the_notice_holds_none_of(&start, &values);
    }
}
