#![cfg(test)]

use crate::server::told_a_pull_request_of;
use crate::session::{Session, assert_taken, errors_of_a_refused};
use crate::work::W;

const START_OF_AN_ADDRESS: &str = "https://code.example/";
const END_OF_AN_ADDRESS: &str = "/pull/12";

fn address_of(length: usize) -> String {
    let owner = "a".repeat(length - START_OF_AN_ADDRESS.len() - END_OF_AN_ADDRESS.len());
    format!("{START_OF_AN_ADDRESS}{owner}{END_OF_AN_ADDRESS}")
}

fn assert_not_sent(addresses: &[&str]) {
    let session = Session::answered(&[]);
    for address in addresses {
        errors_of_a_refused(&session.links(address));

        assert_eq!(
            session.server.arrivals_since_the_last_look(),
            [""; 0],
            "{address:?}"
        );
    }
}

#[test]
fn addresses_that_are_sent() {
    for address in [
        "https://github.com/ada/engine/pull/12",
        "https://gitlab.com/ada/notes/engine/-/merge_requests/1",
        "https://bitbucket.org/ada/engine/pull-requests/907",
        "https://code.example:8443/ada/engine/pulls/12",
        "https://code.example/c/ada%2Fengine/+/12",
        "https://code.example/engine/12",
    ] {
        let session = Session::answered(&[204]);

        assert_taken(&session.links(address));

        assert_eq!(session.said(), [told_a_pull_request_of(W, address)]);
    }
}

#[test]
fn addresses_with_a_secret_or_a_text() {
    assert_not_sent(&[
        "https://ada:s3cret@code.example/ada/engine/pull/12",
        "https://s3cret@code.example/ada/engine/pull/12",
        "https://code.example/ada/engine/pull/12?token=s3cret",
        "https://code.example/ada/engine/pull/12#s3cret",
        "https://code.example/ada/the engine/pull/12",
        "https://code.example/ada/engine\n/pull/12",
        "https://code.example/ada/engin\u{e9}/pull/12",
        "https://code.example/ada/<engine/pull/12",
        "https://code.example/ada/\"engine/pull/12",
    ]);
}

#[test]
fn a_secret_and_a_text_in_another_place_of_an_address() {
    assert_not_sent(&[
        "https://code.example?token=s3cret/ada/engine/pull/12",
        "https://code.example#s3cret/ada/engine/pull/12",
        "https://code.example/ada/engine%/pull/12",
        "https://code.example/ada/engine%2/pull/12",
        "https://code.example/ada/engine%2G/pull/12",
        "https://code.example/ada/engine%20 /pull/12",
    ]);
}

#[test]
fn addresses_of_a_computer() {
    assert_not_sent(&[
        "/Users/ada/engine/pull/12",
        "file:///Users/ada/engine/pull/12",
        "https://localhost/ada/engine/pull/12",
        "https://ada-laptop/ada/engine/pull/12",
        "https://ada-laptop.local/ada/engine/pull/12",
        "https://ada.localhost/ada/engine/pull/12",
        "https://192.168.0.7/ada/engine/pull/12",
        "https://[::1]/ada/engine/pull/12",
    ]);
}

#[test]
fn a_computer_that_is_named_in_another_way() {
    assert_not_sent(&[
        "https://ada-laptop.LOCAL/ada/engine/pull/12",
        "https://[::ffff:192.168.0.7]/ada/engine/pull/12",
        "https://ada-laptop./ada/engine/pull/12",
        "https://.example/ada/engine/pull/12",
        "https://code..example/ada/engine/pull/12",
        "https://code.example:/ada/engine/pull/12",
        "https://code.example:65536/ada/engine/pull/12",
    ]);
}

#[test]
fn addresses_of_something_else() {
    assert_not_sent(&[
        "http://code.example/ada/engine/pull/12",
        "code.example/ada/engine/pull/12",
        "https://code.example/ada/engine",
        "https://code.example/ada/engine/pull/new/move-the-button",
        "https://code.example/ada/engine/pull/12/files",
        "https://code.example/ada/engine/pull/12/",
        "https://code.example/ada/engine/pull/012",
        "https://code.example/ada/engine/pull/0",
        "https://code.example/12",
        "https://code.example/ada//pull/12",
        "",
    ]);
}

#[test]
fn the_longest_address() {
    let longest = address_of(2000);
    let session = Session::answered(&[204]);

    assert_taken(&session.links(&longest));
    errors_of_a_refused(&session.links(&address_of(2001)));

    assert_eq!(session.said(), [told_a_pull_request_of(W, &longest)]);
}
