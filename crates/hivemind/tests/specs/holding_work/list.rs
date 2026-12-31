#![cfg(test)]

use std::thread;
use std::time::Duration;

use crate::server::Reply;
use crate::session_on_the_record::{
    SessionOnTheRecord, assert_done, assert_holds_each, line_of_a_failure, listed,
};

fn assert_prints(answer: &str, output: &str) {
    let ran = listed(answer);

    assert_done(&ran);
    assert_eq!(ran.output, output);
}

fn assert_no_list_from(session: &SessionOnTheRecord, happened: &str) {
    let ran = session.runs(["list"]);

    let line = line_of_a_failure(&ran);
    assert_holds_each(
        &line,
        &[
            happened,
            "The works were not read",
            "it is not known which this session holds",
        ],
    );
    assert!(ran.lasted < Duration::from_secs(12), "{:?}", ran.lasted);
}

#[test]
fn works_in_each_group() {
    assert_prints(
        r#"{"yours":[{"name":"oil-the-lift"},{"name":"move-the-button"}],"others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d"}}],"free":[]}"#,
        r"Held by this session:
  oil-the-lift
  move-the-button
Held by other sessions:
  paint-the-door
    holder: 0a1b2c3d
Held by no session:
  none
",
    );
}

#[test]
fn works_that_nobody_holds_alone() {
    assert_prints(
        r#"{"yours":[],"others":[],"free":[{"name":"sweep-the-hall"},{"name":"air-the-attic"}]}"#,
        r"Held by this session:
  none
Held by other sessions:
  none
Held by no session:
  sweep-the-hall
  air-the-attic
",
    );
}

#[test]
fn two_works_of_other_sessions() {
    assert_prints(
        r#"{"yours":[],"others":[{"name":"sweep-the-hall","holder":{"session":"0a1b2c3d"}},{"name":"air-the-attic","holder":{"session":"0a1b2c3d"}}],"free":[]}"#,
        r"Held by this session:
  none
Held by other sessions:
  sweep-the-hall
    holder: 0a1b2c3d
  air-the-attic
    holder: 0a1b2c3d
Held by no session:
  none
",
    );
}

#[test]
fn a_work_for_a_person_in_each_of_the_three_groups() {
    assert_prints(
        r#"{"yours":[{"name":"oil-the-lift","forYou":true,"youOpened":true}],"others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d"},"forYou":true}],"free":[{"name":"sweep-the-hall","forYou":false,"youOpened":null}]}"#,
        r"Held by this session:
  oil-the-lift
Held by other sessions:
  paint-the-door
    holder: 0a1b2c3d
Held by no session:
  sweep-the-hall
",
    );
}

#[test]
fn two_places_are_missing() {
    let ran = listed(
        r#"{"yours":[{"name":"move-the-button"}],"others":[],"free":[],"notRead":["Lifts & Sons",null]}"#,
    );

    let errors = ran.errors();
    assert_eq!(ran.status, Some(1), "{errors}");
    assert_eq!(errors.lines().count(), 1, "{errors}");
    assert_holds_each(
        &errors,
        &[
            "Lifts & Sons",
            "without an organization",
            "are missing from the list",
            "It is not known who holds them, this session among them",
        ],
    );
    assert_eq!(
        ran.output,
        r"Held by this session:
  move-the-button
Held by other sessions:
  none that was read
Held by no session:
  none that was read
"
    );
}

#[test]
fn the_name_of_a_place_that_looks_like_the_output() {
    let errors =
        listed(r#"{"yours":[],"others":[],"free":[],"notRead":["Acme\nHeld by this session:"]}"#)
            .errors();

    assert_eq!(errors.lines().count(), 1, "{errors}");
    assert_holds_each(&errors, &["Acme Held by this session:"]);
}

#[test]
fn no_list() {
    assert_no_list_from(&SessionOnTheRecord::that_reaches_no_server(), "no answer");
    thread::scope(|scope| {
        for (reply, happened) in [
            (Reply::silence(), "within 10 seconds"),
            (Reply::of(401, ""), "401"),
            (Reply::of(500, ""), "500"),
            (Reply::of(200, "{}"), "JSON of another form"),
        ] {
            scope.spawn(move || {
                assert_no_list_from(&SessionOnTheRecord::with(vec![reply]), happened);
            });
        }
    });
}
