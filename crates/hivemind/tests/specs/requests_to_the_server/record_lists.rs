#![cfg(test)]

use crate::runs::{Ran, ran_with};
use crate::server::Reply;
use crate::session_on_the_record::{
    EMPTY_LIST, S, SessionOnTheRecord, assert_done, assert_holds_each, command_in_no_session,
    line_of_a_failure, listed,
};
use crate::work::KEY;

const HOLDER: &str = r#""holder":{"session":"0a1b2c3d"}"#;
const LARGEST_ANSWER: usize = 1_000_000;

fn list_with(works: &[&str]) -> String {
    let entries_with = |beside: &str| {
        works
            .iter()
            .map(|work| format!("{{{work}{beside}}}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        r#"{{"yours":[{}],"others":[{}],"free":[{}]}}"#,
        entries_with(""),
        entries_with(&format!(",{HOLDER}")),
        entries_with("")
    )
}

fn list_with_not_read(places: &str) -> String {
    list_with(&[r#""name":"move-the-button""#]).replacen(
        '{',
        &format!(r#"{{"notRead":{places},"#),
        1,
    )
}

fn list_with_the_holder(holder: &str) -> String {
    format!(r#"{{"yours":[],"others":[{{"name":"paint-the-door","holder":{holder}}}],"free":[]}}"#)
}

fn list_with_the_color(color: &str) -> String {
    format!(r#"{{"yours":[],"others":[],"free":[],"color":"{color}"}}"#)
}

fn list_with_bytes(count: usize) -> String {
    let list = list_with_the_color(&"a".repeat(count - list_with_the_color("").len()));
    assert_eq!(list.len(), count);
    list
}

fn output_of(answer: &str) -> String {
    let ran = listed(answer);
    assert_done(&ran);
    ran.output
}

fn assert_no_list(ran: &Ran) {
    assert_holds_each(&line_of_a_failure(ran), &["The works were not read"]);
}

#[test]
fn a_session_asks() {
    let session = SessionOnTheRecord::with(vec![Reply::of(200, EMPTY_LIST)]);
    let address = session.server.address();
    session
        .computer
        .replace_in_the_settings(&address, &format!("{address}/hivemind"));

    assert_done(&session.runs(["list"]));

    let requests = session.seen().requests;
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(
        request.line,
        format!("GET /hivemind/works?session={S} HTTP/1.1")
    );
    assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
    assert_eq!(request.header("content-type"), None);
    assert_eq!(request.body, "");
    let holding_the_key = request
        .headers
        .iter()
        .filter(|(_, value)| value.contains(KEY));
    assert_eq!(holding_the_key.count(), 1);
}

#[test]
fn no_session_asks() {
    let session = SessionOnTheRecord::with(vec![Reply::of(200, EMPTY_LIST)]);

    assert_done(&ran_with(&mut command_in_no_session(
        &session.computer,
        ["list"],
    )));

    assert_eq!(session.said(), ["GET /works "]);
}

#[test]
fn one_work_in_each_group() {
    let output = output_of(
        r#"{"yours":[{"name":"move-the-button"}],"others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive","workedAt":"2026-12-29T10:15:00Z"}}],"free":[{"name":"oil-the-lift","next":"Buy oil"}]}"#,
    );

    assert_eq!(
        output,
        r"Held by this session:
  move-the-button
Held by other sessions:
  paint-the-door
    holder: 0a1b2c3d on ada-laptop, alive, last worked 2026-12-29T10:15:00Z
Held by no session:
  oil-the-lift
    next: Buy oil
"
    );
}

#[test]
fn works_that_were_let_go_of() {
    let output = output_of(
        r#"{"yours":[],"others":[],"free":[{"name":"oil-the-lift","wasYours":true},{"name":"paint-the-door","wasYours":false},{"name":"air-the-attic","wasYours":null},{"name":"sweep-the-yard"}]}"#,
    );

    assert_holds_each(
        &output,
        &[
            "\nHeld by no session:\n  oil-the-lift\n  paint-the-door\n  air-the-attic\n  sweep-the-yard\n",
        ],
    );
    assert_no_list(&listed(
        r#"{"yours":[],"others":[],"free":[{"name":"oil-the-lift","wasYours":"yes"}]}"#,
    ));
}

#[test]
fn a_work_with_every_value() {
    const VALUES: &str = "    request: r\n    part 1, not done: x\n    part 2, done: y\n    what: a\n    progress: b\n    waits: c\n    next: d\n    branch: engine:feat/a #12\n";

    let output = output_of(&list_with(&[
        r#""name":"oil-the-lift","request":"r","parts":[{"text":"x","done":false},{"text":"y","done":true}],"what":"a","progress":"b","waits":"c","next":"d","branches":[{"repository":"engine","name":"feat/a","pullRequest":12}]"#,
    ]));

    assert_eq!(
        output,
        format!(
            "Held by this session:\n  oil-the-lift\n{VALUES}Held by other sessions:\n  oil-the-lift\n    holder: 0a1b2c3d\n{VALUES}Held by no session:\n  oil-the-lift\n{VALUES}"
        )
    );
}

#[test]
fn works_of_several_organizations() {
    let works = [
        r#","organization":"Acme""#,
        r#","organization":"org-1""#,
        r#","organization":null"#,
        "",
    ]
    .map(|place| format!(r#""name":"move-the-button"{place}"#));
    let entries = |holder: &str| {
        [
            "organization: Acme",
            "organization: org-1",
            "without an organization",
        ]
        .map(|place| format!("  move-the-button\n    {place}\n{holder}"))
        .concat()
            + &format!("  move-the-button\n{holder}")
    };

    let output = output_of(&list_with(&works.each_ref().map(String::as_str)));

    assert_eq!(
        output,
        format!(
            "Held by this session:\n{}Held by other sessions:\n{}Held by no session:\n{}",
            entries(""),
            entries("    holder: 0a1b2c3d\n"),
            entries("")
        )
    );
    assert_no_list(&listed(
        r#"{"yours":[{"name":"move-the-button","organization":7}],"others":[],"free":[]}"#,
    ));
}

#[test]
fn places_that_were_not_read() {
    let some_missing = listed(&list_with_not_read(r#"["Acme","org-1",null]"#));

    let whole = output_of(&list_with(&[r#""name":"move-the-button""#]));
    assert_eq!(some_missing.output, whole);
    assert_eq!(some_missing.status, Some(1));
    assert_holds_each(
        &some_missing.errors(),
        &["Acme, org-1, those without an organization"],
    );
    for places in ["null", "[]"] {
        assert_eq!(output_of(&list_with_not_read(places)), whole);
    }
    for places in [r#""Acme""#, "[7]"] {
        assert_no_list(&listed(&list_with_not_read(places)));
    }
}

#[test]
fn texts_of_a_holder_that_are_of_another_form_and_the_largest_answer() {
    let output = output_of(&list_with_the_holder(
        r#"{"session":"0a1b2c3d-ce5c","workedAt":"yesterday"}"#,
    ));

    assert_holds_each(
        &output,
        &["    holder: 0a1b2c3d-ce5c, last worked yesterday\n"],
    );
    output_of(&list_with_bytes(LARGEST_ANSWER));
}

#[test]
fn a_holder_of_which_little_is_known() {
    for (holder, told) in [
        (r#"{"session":"0a1b2c3d"}"#, "0a1b2c3d"),
        (
            r#"{"session":"0a1b2c3d","computer":null,"state":null,"workedAt":null,"person":null}"#,
            "0a1b2c3d",
        ),
        (
            r#"{"session":"0a1b2c3d","state":"asleep","mood":7}"#,
            "0a1b2c3d, asleep",
        ),
    ] {
        assert_holds_each(
            &output_of(&list_with_the_holder(holder)),
            &[&format!("    holder: {told}\n")],
        );
    }
}

#[test]
fn the_person_of_a_holder() {
    assert_holds_each(
        &output_of(&list_with_the_holder(
            r#"{"session":"0a1b2c3d","person":"Ada Park"}"#,
        )),
        &["    holder: 0a1b2c3d of Ada Park\n"],
    );
    assert_no_list(&listed(&list_with_the_holder(
        r#"{"session":"0a1b2c3d","person":7}"#,
    )));
}

#[test]
fn a_holder_of_another_form() {
    for holder in [
        "{}",
        r#"{"session":7}"#,
        r#"{"session":"0a1b2c3d","computer":7}"#,
        r#"{"session":"0a1b2c3d","state":7}"#,
        r#"{"session":"0a1b2c3d","workedAt":7}"#,
    ] {
        assert_no_list(&listed(&list_with_the_holder(holder)));
    }
}

#[test]
fn another_form() {
    for status in [201, 401, 404, 409, 500] {
        let session = SessionOnTheRecord::with(vec![Reply::of(status, EMPTY_LIST)]);
        assert_no_list(&session.runs(["list"]));
    }
    for answer in [
        "no JSON",
        r#"{"others":[],"free":[]}"#,
        r#"{"yours":[],"free":[]}"#,
        r#"{"yours":[],"others":[]}"#,
        r#"{"yours":null,"others":[],"free":[]}"#,
        r#"{"yours":[],"others":null,"free":[]}"#,
        r#"{"yours":[],"others":[],"free":null}"#,
        r#"{"yours":[{"what":"a"}],"others":[],"free":[]}"#,
        r#"{"yours":[],"others":[],"free":[{"name":"  next: Buy oil"}]}"#,
        r#"{"yours":[],"others":[{"name":"paint-the-door"}],"free":[]}"#,
        r#"{"yours":[{"name":"paint-the-door","request":"a","parts":[{"text":"b"}]}],"others":[],"free":[]}"#,
        &list_with_bytes(LARGEST_ANSWER + 1),
    ] {
        assert_no_list(&listed(answer));
    }
}
