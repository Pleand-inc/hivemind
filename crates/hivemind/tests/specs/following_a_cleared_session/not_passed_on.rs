#![cfg(test)]

use std::fs;

use super::{
    NOT_KNOWN, NOT_PASSED_ON, R, TAKES_IT_OVER, U, Window, beginning_after_a_clear, first_line_of,
    followed, reminder_of,
};
use crate::requests_to_the_server::redirects::redirect;
use crate::server::Reply;
use crate::session_on_the_record::{
    S, VARIABLE_OF_THE_SESSION, address_at_which_nothing_listens, assert_holds_each,
};
use crate::telling_a_session_its_works::assert_says_that_no_works_were_read;

type Spoil = fn(&Window);

fn assert_says(line: &str, what_became_of_the_works: &str, cause: &str) {
    assert!(
        line.starts_with("This session follows f06b9564 after `/clear`"),
        "{line}"
    );
    assert_holds_each(line, &TAKES_IT_OVER);
    assert_holds_each(line, &["by its name", cause]);
    for said in [NOT_PASSED_ON, NOT_KNOWN] {
        assert_eq!(
            line.contains(said),
            said == what_became_of_the_works,
            "{line}"
        );
    }
}

#[test]
fn the_server_does_not_take_it() {
    for (answer, what_became_of_the_works, cause) in [
        (Reply::of(404, ""), NOT_PASSED_ON, "404"),
        (Reply::of(409, ""), NOT_PASSED_ON, "409"),
        (Reply::of(401, ""), NOT_KNOWN, "401"),
        (Reply::of(403, ""), NOT_KNOWN, "403"),
        (Reply::of(500, ""), NOT_KNOWN, "500"),
        (Reply::of(200, "{}"), NOT_KNOWN, "another form"),
        (
            redirect(307, "https://elsewhere.example/works"),
            NOT_KNOWN,
            "307",
        ),
        (Reply::closed(), NOT_KNOWN, "no answer"),
    ] {
        let window = Window::answered_with(vec![answer]);

        let reminder = window.reminder_of_r_after_s();

        assert_says(first_line_of(&reminder), what_became_of_the_works, cause);
    }
}

fn assert_holds_that_line_and_no_works(
    reminder: &str,
    what_became_of_the_works: &str,
    cause: &str,
) {
    let [line, without_the_works] = reminder.lines().collect::<Vec<_>>()[..] else {
        panic!("{reminder}")
    };
    assert_says(line, what_became_of_the_works, cause);
    assert_says_that_no_works_were_read(without_the_works, &[cause]);
}

fn nothing_listens(window: &Window) {
    window.computer.replace_in_the_settings(
        &window.server.address(),
        &address_at_which_nothing_listens(),
    );
}

fn has_settings_that_cannot_be_used(window: &Window) {
    window
        .computer
        .replace_in_the_settings(r#""take""#, r#""takes":true,"take""#);
}

#[test]
fn a_server_that_cannot_be_reached() {
    let spoils: [(Spoil, _, _); 3] = [
        (nothing_listens, NOT_KNOWN, "no answer"),
        (|_| {}, NOT_KNOWN, "within 5 seconds"),
        (has_settings_that_cannot_be_used, NOT_PASSED_ON, "takes"),
    ];
    for (spoil, what_became_of_the_works, cause) in spoils {
        let window = Window::answered_with(vec![Reply::silence()]);
        spoil(&window);

        let reminder = window.reminder_of_r_after_s();

        assert_holds_that_line_and_no_works(&reminder, what_became_of_the_works, cause);
    }
}

#[test]
fn places_that_were_not_read() {
    let window = Window::answered_with(vec![Reply::of(
        200,
        r#"{"yours":[{"name":"move-the-button"}],"others":[],"free":[],"notRead":["Acme"]}"#,
    )]);

    let reminder = window.reminder_of_r_after_s();

    assert_eq!(window.arrivals(), [followed(R, &[S])]);
    let (line, works) = reminder.split_once('\n').unwrap();
    assert_says(line, NOT_KNOWN, "each place");
    assert!(works.starts_with("The record of works, "), "{reminder}");
    assert_holds_each(
        works,
        &[
            "\n  move-the-button\n",
            "\nHeld by other sessions: 0.",
            "missing here: Acme",
        ],
    );
}

#[test]
fn two_earlier_sessions() {
    let window = Window::answered_with(vec![Reply::of(404, "")]);
    window.is_cleared_of(S);
    window.is_cleared_of(R);

    let reminder = window.reminder_after_a_clear(U);

    let line = first_line_of(&reminder);
    assert!(
        line.starts_with("This session follows f06b9564 and 1c9d2e7a after `/clear`, and the works that they held were not passed on to it."),
        "{line}"
    );
    assert_holds_each(line, &["gives to one of them"]);
}

fn has_no_settings_file(window: &Window) {
    fs::remove_file(window.computer.settings_file()).unwrap();
}

fn has_no_key(window: &Window) {
    fs::remove_file(window.computer.key_file()).unwrap();
}

#[test]
fn a_computer_that_is_not_set_up() {
    let spoils: [Spoil; 2] = [has_no_settings_file, has_no_key];
    for spoil in spoils {
        let window = Window::answered_with(Vec::new());
        spoil(&window);

        let reminder = window.reminder_of_r_after_s();

        assert_says_that_no_works_were_read(&reminder, &[]);
        assert_eq!(window.arrivals(), [""; 0]);
    }
}

#[test]
fn a_session_that_is_not_known() {
    let window = Window::answered_with(Vec::new());
    window.is_cleared_of(S);
    let mut hook = window.hook();
    let started = beginning_after_a_clear("7", &mut hook);

    let reminder = reminder_of(&started.ended());

    assert_says_that_no_works_were_read(&reminder, &[VARIABLE_OF_THE_SESSION]);
    assert_eq!(window.arrivals(), [""; 0]);
    window.begins_after_a_clear(R);
    assert_eq!(window.arrivals()[0], followed(R, &[S]));
}
