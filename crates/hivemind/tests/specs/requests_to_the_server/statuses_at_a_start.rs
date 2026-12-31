#![cfg(test)]

use std::thread;

use super::redirects::redirect;
use super::waiting::slowly;
use crate::server::{Reply, answer_with};
use crate::session_on_the_record::{SessionOnTheRecord, assert_holds_each, line_of_a_failure};
use crate::telling_a_person_what_to_mend::{
    STARTUP, THE_KEY_IS_NOT_TAKEN, no_record_at_the_address_in, notice_in, said_after,
};
use crate::telling_a_session_its_works::Start;

const BODY: &str = r#"{"error":"unknown key"}"#;
const KEEPS_NONE: &str = r#"{"error":{"code":"no-record"}}"#;
const HEAD_OF_A_REFUSAL: &[u8] = b"HTTP/1.1 401 Status\r\nContent-Length: 100\r\n\r\n";
const HEAD_OF_A_404: &[u8] = b"HTTP/1.1 404 Status\r\nContent-Length: 100\r\n\r\n";
const SPEAKS_OF_THE_KEY: &str = "WWW-Authenticate: Bearer error=\"invalid_token\"\r\n";

#[derive(Debug, PartialEq, Eq)]
enum Read {
    KeyNotTaken,
    NoRecordAtTheAddress(u16),
    NeitherOfTheTwo,
}

fn read_in(reply: Reply) -> Read {
    let start = Start::of_a_computer_that_takes_no_work();
    start.session.server.answers_each_list_with(reply);
    let settings = start.session.computer.settings_file();

    let told = said_after(STARTUP, &mut start.hook()).to_the_person;

    let Some(line) = told else {
        return Read::NeitherOfTheTwo;
    };
    let cause = notice_in(&line).cause;
    if cause == THE_KEY_IS_NOT_TAKEN {
        return Read::KeyNotTaken;
    }
    (300..=404)
        .find(|status| cause == no_record_at_the_address_in(settings.to_str().unwrap(), *status))
        .map_or_else(|| panic!("{cause}"), Read::NoRecordAtTheAddress)
}

#[test]
fn each_status() {
    assert_eq!(read_in(Reply::of(401, BODY)), Read::KeyNotTaken);

    for (status, body) in [(404, BODY), (300, BODY), (304, ""), (399, BODY)] {
        assert_eq!(
            read_in(Reply::of(status, body)),
            Read::NoRecordAtTheAddress(status)
        );
    }
    for status in [301, 302, 303, 307, 308] {
        assert_eq!(
            read_in(redirect(status, "https://elsewhere.example/works")),
            Read::NoRecordAtTheAddress(status)
        );
    }

    for status in [400, 403, 408, 429, 500, 503] {
        assert_eq!(
            read_in(Reply::of(status, BODY)),
            Read::NeitherOfTheTwo,
            "{status}"
        );
    }
}

#[test]
fn a_header_that_speaks_of_the_key() {
    let with_the_header =
        |status| read_in(Reply::whole(answer_with(SPEAKS_OF_THE_KEY, status, "")));

    assert_eq!(with_the_header(403), Read::NeitherOfTheTwo);
    assert_eq!(with_the_header(404), Read::NoRecordAtTheAddress(404));
}

#[test]
fn the_code_of_a_server_that_keeps_no_record() {
    for body in [
        r#"{"error":{"code":"no-record","message":"This server keeps no works."}}"#,
        r#"{"error":{"code":"no-record"}}"#,
    ] {
        let start = Start::of_a_computer_that_takes_no_work();
        start
            .session
            .server
            .answers_each_list_with(Reply::of(404, body));
        let said = said_after(STARTUP, &mut start.hook());
        let list = SessionOnTheRecord::with(vec![Reply::of(404, body)]).runs(["list"]);

        for text in [
            said.to_the_person.unwrap(),
            said.to_the_session.unwrap(),
            line_of_a_failure(&list),
        ] {
            assert_holds_each(&text, &["keeps no record of works"]);
            assert!(
                !text.contains("404") && !text.contains("This server keeps no works"),
                "{text}"
            );
        }
    }
}

#[test]
fn another_answer_than_that_of_a_server_that_keeps_no_record() {
    for (status, body, read) in [
        (
            404,
            r#"{"error":{"code":"missing"}}"#,
            Read::NoRecordAtTheAddress(404),
        ),
        (
            404,
            r#"{"error":"no-record"}"#,
            Read::NoRecordAtTheAddress(404),
        ),
        (404, "no-record", Read::NoRecordAtTheAddress(404)),
        (307, KEEPS_NONE, Read::NoRecordAtTheAddress(307)),
        (403, KEEPS_NONE, Read::NeitherOfTheTwo),
        (409, KEEPS_NONE, Read::NeitherOfTheTwo),
        (500, KEEPS_NONE, Read::NeitherOfTheTwo),
    ] {
        assert_eq!(read_in(Reply::of(status, body)), read);

        let list = SessionOnTheRecord::with(vec![Reply::of(status, body)]).runs(["list"]);
        let line = line_of_a_failure(&list);
        assert_holds_each(&line, &[&status.to_string()]);
        assert!(!line.contains("keeps no record"), "{line}");
    }
}

#[test]
fn an_answer_that_is_not_there() {
    let too_large = " ".repeat(1_000_001);
    let too_large_with_the_code = format!("{KEEPS_NONE}{too_large}");
    thread::scope(|scope| {
        for reply in [
            Reply::closed(),
            Reply::of(200, "{}"),
            slowly(HEAD_OF_A_REFUSAL, vec![b' '; 100]),
            slowly(HEAD_OF_A_404, vec![b' '; 100]),
            Reply::of(401, &too_large),
            Reply::of(404, &too_large),
            Reply::of(307, &too_large),
            Reply::of(404, &too_large_with_the_code),
        ] {
            scope.spawn(|| assert_eq!(read_in(reply), Read::NeitherOfTheTwo));
        }
    });
}
