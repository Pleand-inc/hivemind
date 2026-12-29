#![cfg(test)]

use crate::session_on_the_record::{assert_done, listed};

fn entry_of_a_work_with(values: &str) -> String {
    let ran = listed(&format!(
        r#"{{"yours":[],"others":[{{"name":"paint-the-door",{values}}}],"free":[]}}"#
    ));
    assert_done(&ran);
    ran.output
        .strip_prefix("Held by this session:\n  none\nHeld by other sessions:\n")
        .and_then(|rest| rest.strip_suffix("Held by no session:\n  none\n"))
        .unwrap()
        .to_owned()
}

#[test]
fn every_value() {
    assert_eq!(
        entry_of_a_work_with(
            r#""organisation":"Lifts & Sons","holder":{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive","workedAt":"2026-12-29T10:15:00Z"},"what":"a","progress":"b","waits":"c","next":"d","branches":[{"repository":"engine","name":"feat/move","pullRequest":12},{"repository":"notes","name":"docs/move"}]"#
        ),
        r"  paint-the-door
    organisation: Lifts & Sons
    holder: 0a1b2c3d on ada-laptop, alive, last worked 2026-12-29T10:15:00Z
    what: a
    progress: b
    waits: c
    next: d
    branch: engine:feat/move #12
    branch: notes:docs/move
"
    );
}

#[test]
fn one_name_in_three_places() {
    let ran = listed(
        r#"{"yours":[],"others":[],"free":[{"name":"oil-the-lift","organisation":"Acme"},{"name":"oil-the-lift","organisation":null},{"name":"oil-the-lift"}]}"#,
    );

    assert_done(&ran);
    assert!(
        ran.output.ends_with(
            r"Held by no session:
  oil-the-lift
    organisation: Acme
  oil-the-lift
    without an organisation
  oil-the-lift
"
        ),
        "{}",
        ran.output
    );
}

#[test]
fn values_that_are_missing() {
    for (beside_the_session, told) in [
        (r#""computer":"ada-laptop""#, " on ada-laptop"),
        (r#""state":"silent""#, ", silent"),
        (
            r#""workedAt":"2026-12-29T10:15:00Z""#,
            ", last worked 2026-12-29T10:15:00Z",
        ),
    ] {
        assert_eq!(
            entry_of_a_work_with(&format!(
                r#""what":null,"progress":null,"waits":"","branches":[],"holder":{{"session":"0a1b2c3d",{beside_the_session}}}"#
            )),
            format!("  paint-the-door\n    holder: 0a1b2c3d{told}\n")
        );
    }
}
