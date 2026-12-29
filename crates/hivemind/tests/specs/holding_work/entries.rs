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
fn a_work_with_a_request_in_each_group() {
    const WORK: &str = r#""name":"oil-the-lift","organisation":"Acme","request":"r","parts":[{"text":"x","done":true},{"text":"y","done":false},{"text":"z","done":true}],"what":"a""#;
    let entry = |holder: &str| {
        format!(
            r"  oil-the-lift
    organisation: Acme
{holder}    request: r
    part 1, done: x
    part 2, not done: y
    part 3, done: z
    what: a
"
        )
    };

    let ran = listed(&format!(
        r#"{{"yours":[{{{WORK}}}],"others":[{{{WORK},"holder":{{"session":"0a1b2c3d"}}}}],"free":[{{{WORK}}}]}}"#
    ));

    assert_done(&ran);
    assert_eq!(
        ran.output,
        format!(
            "Held by this session:\n{}Held by other sessions:\n{}Held by no session:\n{}",
            entry(""),
            entry("    holder: 0a1b2c3d\n"),
            entry("")
        )
    );
}

#[test]
fn a_request_without_parts_and_none() {
    for (values, line) in [
        (r#""request":"r","#, "    request: r\n"),
        (r#""request":null,"parts":[],"#, ""),
        (r#""request":"","#, ""),
        ("", ""),
    ] {
        assert_eq!(
            entry_of_a_work_with(&format!(r#"{values}"holder":{{"session":"0a1b2c3d"}}"#)),
            format!("  paint-the-door\n    holder: 0a1b2c3d\n{line}"),
            "{values}"
        );
    }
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
