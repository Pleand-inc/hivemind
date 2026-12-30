#![cfg(test)]

use crate::session_on_the_record::{
    Act, OPEN, START, SessionOnTheRecord, assert_done, assert_holds_each,
};

const NOT_HELD: &str = "The record does not hold the request as this command gave it.";
const MOVE_IT_LEFT: &str =
    r#","request":"Move it","parts":[{"text":"Left","done":false},{"text":"Down","done":true}]"#;
const LINES_OF_MOVE_IT_LEFT: &str =
    "    request: Move it\n    part 1, not done: Left\n    part 2, done: Down\n";
const OIL_IT: [&str; 4] = ["--request", "Oil it", "--part", "Buy oil"];

fn output_when_answered(act: Act, values: &[&str], beside: &str) -> String {
    let session = SessionOnTheRecord::with(vec![act.done_with(beside)]);
    let ran = session.runs(act.words_with(values));
    assert_done(&ran);
    ran.output
}

fn line_under_the_entry(output: &str, entry: &str) -> String {
    let line = output
        .strip_prefix(entry)
        .and_then(|rest| rest.strip_suffix('\n'))
        .unwrap_or_else(|| panic!("{output}"));
    assert!(!line.contains('\n'), "{output}");
    line.to_owned()
}

#[test]
fn a_work_that_this_session_held_before() {
    const HELD: &str = r#","request":"Move it","parts":[{"text":"Left","done":false}]"#;
    const LINES: &str = "    request: Move it\n    part 1, not done: Left\n";
    for (values, held, lines) in [
        (&["--request", "Move it down"][..], HELD, LINES),
        (&["--request", "Move it", "--part", "Right"], HELD, LINES),
        (
            &["--request", "Move it", "--part", "Left", "--part", "Right"],
            HELD,
            LINES,
        ),
        (&["--request", "Move it"], "", ""),
    ] {
        let output = output_when_answered(START, values, held);

        assert_eq!(
            line_under_the_entry(
                &output,
                &format!("Held by this session:\n  move-the-button\n{lines}")
            ),
            format!("{NOT_HELD} `hivemind work request` writes it.")
        );
    }
}

#[test]
fn two_parts_in_another_order() {
    let output = output_when_answered(
        START,
        &["--request", "Move it", "--part", "Down", "--part", "Left"],
        MOVE_IT_LEFT,
    );

    assert_holds_each(&output, &[NOT_HELD]);
}

#[test]
fn a_record_that_holds_what_was_given() {
    for values in [
        &["--request", "Move it", "--part", "Left", "--part", "Down"][..],
        &["--request", "Move it"],
        &[],
    ] {
        assert_eq!(
            output_when_answered(START, values, MOVE_IT_LEFT),
            format!("Held by this session:\n  move-the-button\n{LINES_OF_MOVE_IT_LEFT}")
        );
    }
}

#[test]
fn a_server_that_keeps_no_request() {
    for (act, entry, line) in [
        (
            OPEN,
            "Held by no session:\n  move-the-button\n",
            "A session that holds the work writes it: `hivemind work claim`, and then `hivemind work request`.",
        ),
        (
            START,
            "Held by this session:\n  move-the-button\n",
            "`hivemind work request` writes it.",
        ),
    ] {
        assert_eq!(
            line_under_the_entry(&output_when_answered(act, &OIL_IT, ""), entry),
            format!("{NOT_HELD} {line}")
        );
    }
}

#[test]
fn the_place_of_a_work_that_was_opened() {
    for (place, option) in [
        (r#""Lifts & Sons""#, "--organization 'Lifts & Sons'"),
        ("null", "--without-organization"),
    ] {
        let output =
            output_when_answered(OPEN, &OIL_IT[..2], &format!(r#","organization":{place}"#));

        let line = output.lines().last().unwrap();
        assert_holds_each(
            line,
            &[
                NOT_HELD,
                &format!("`hivemind work claim {option}`, and then `hivemind work request`"),
            ],
        );
    }
}
