#![cfg(test)]

use super::{STARTUP, said_after};
use crate::requests_to_the_server::certificates::Authority;
use crate::server::Reply;
use crate::session_on_the_record::{address_at_which_nothing_listens, assert_holds_each};
use crate::telling_a_session_its_works::{Start, assert_says_that_no_works_were_read};

const ADDRESS_WHOSE_NAME_IS_NOT_KNOWN: &str = "https://work.invalid";

fn assert_that_the_session_alone_is_told(start: &Start, cause: &str) {
    let said = said_after(STARTUP, &mut start.hook());

    assert_eq!(said.to_the_person, None, "{cause}");
    assert_says_that_no_works_were_read(&said.to_the_session.unwrap(), &[cause]);
}

#[test]
fn a_server_that_cannot_be_reached() {
    let over_tls = Authority::new().server_for("localhost");
    for (address, cause) in [
        (address_at_which_nothing_listens(), "no answer"),
        (ADDRESS_WHOSE_NAME_IS_NOT_KNOWN.to_owned(), "no answer"),
        (over_tls.address_over_tls(), "certificate"),
    ] {
        let start = Start::of_a_computer_that_takes_no_work();
        start.reaches(&address);

        assert_that_the_session_alone_is_told(&start, cause);
    }

    for (reply, cause) in [
        (Reply::silence(), "within 5 seconds"),
        (Reply::closed(), "no answer"),
    ] {
        let start = Start::of_a_computer_that_takes_no_work();
        start.is_answered_by(reply);

        assert_that_the_session_alone_is_told(&start, cause);
    }
}

#[test]
fn a_server_that_is_not_well() {
    let too_large = " ".repeat(1_000_001);
    for (status, body, cause) in [
        (403, "", "403"),
        (429, "", "429"),
        (500, "", "500"),
        (503, "", "503"),
        (200, "<html>", "no JSON"),
        (200, "{}", "another form"),
        (200, too_large.as_str(), "larger than"),
    ] {
        let start = Start::of_a_computer_that_takes_no_work();
        start.is_answered_by(Reply::of(status, body));

        assert_that_the_session_alone_is_told(&start, cause);
    }
}

#[test]
fn a_place_that_was_not_read() {
    let start = Start::of_a_computer_that_takes_no_work();
    start.is_answered_by(Reply::of(
        200,
        r#"{"yours":[],"others":[],"free":[],"notRead":["Acme"]}"#,
    ));

    let said = said_after(STARTUP, &mut start.hook());

    assert_eq!(said.to_the_person, None);
    assert_holds_each(&said.to_the_session.unwrap(), &["Acme"]);
}
