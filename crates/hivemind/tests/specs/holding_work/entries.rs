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
            r#""organization":"Lifts & Sons","holder":{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive","workedAt":"2026-12-29T10:15:00Z"},"what":"a","progress":"b","waits":"c","next":"d","branches":[{"repository":"engine","name":"feat/move","pullRequest":12},{"repository":"notes","name":"docs/move"}]"#
        ),
        r"  paint-the-door
    organization: Lifts & Sons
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
    const WORK: &str = r#""name":"oil-the-lift","organization":"Acme","request":"r","parts":[{"text":"x","done":true},{"text":"y","done":false},{"text":"z","done":true}],"what":"a""#;
    let entry = |holder: &str| {
        format!(
            r"  oil-the-lift
    organization: Acme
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
        r#"{"yours":[],"others":[],"free":[{"name":"oil-the-lift","organization":"Acme"},{"name":"oil-the-lift","organization":null},{"name":"oil-the-lift"}]}"#,
    );

    assert_done(&ran);
    assert!(
        ran.output.ends_with(
            r"Held by no session:
  oil-the-lift
    organization: Acme
  oil-the-lift
    without an organization
  oil-the-lift
"
        ),
        "{}",
        ran.output
    );
}

#[test]
fn the_person_of_a_holder_and_an_opener() {
    for (opener, told) in [
        (
            r#"{"session":"9f8e7d6c","computer":"ben-desk","person":"Ben Lee"}"#,
            "9f8e7d6c of Ben Lee on ben-desk",
        ),
        (
            r#"{"session":"9f8e7d6c","person":"Ben Lee"}"#,
            "9f8e7d6c of Ben Lee",
        ),
        (r#"{"session":"9f8e7d6c"}"#, "9f8e7d6c"),
    ] {
        assert_eq!(
            entry_of_a_work_with(&format!(
                r#""holder":{{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park","state":"alive"}},"opener":{opener},"request":"r""#
            )),
            format!(
                "  paint-the-door\n    holder: 0a1b2c3d of Ada Park on ada-laptop, alive\n    opener: {told}\n    request: r\n"
            )
        );
    }
}

#[test]
fn the_person_that_a_work_is_for() {
    for (person, line) in [
        (r#","for":"Ada Park""#, "    for: Ada Park\n"),
        (r#","for":null"#, ""),
        (r#","for":"""#, ""),
        ("", ""),
    ] {
        let work = format!(
            r#""name":"oil-the-lift","opener":{{"session":"9f8e7d6c"}},"request":"r"{person}"#
        );
        let entry = |holder: &str| {
            format!("  oil-the-lift\n{holder}    opener: 9f8e7d6c\n{line}    request: r\n")
        };

        let ran = listed(&format!(
            r#"{{"yours":[{{{work}}}],"others":[{{{work},"holder":{{"session":"0a1b2c3d"}}}}],"free":[{{{work}}}]}}"#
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
