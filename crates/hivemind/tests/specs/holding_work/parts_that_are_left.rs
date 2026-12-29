#![cfg(test)]

use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, NOTE, RELEASE, SessionOnTheRecord, TICK, assert_done,
};

const ONE_LEFT: &str =
    r#","request":"r","parts":[{"text":"a","done":true},{"text":"b","done":false}]"#;

fn output_when_answered(act: Act, beside: &str) -> String {
    let session = SessionOnTheRecord::with(vec![act.done_with(beside)]);
    let ran = session.runs(act.words());
    assert_done(&ran);
    ran.output
}

#[test]
fn two_of_five_parts_are_not_done() {
    let output = output_when_answered(
        COMPLETE,
        r#","request":"r","parts":[{"text":"a","done":true},{"text":"b","done":true},{"text":"c","done":true},{"text":"d","done":false},{"text":"e","done":false}]"#,
    );

    assert_eq!(
        output,
        r"Completed:
  move-the-button
    request: r
    part 1, done: a
    part 2, done: b
    part 3, done: c
    part 4, not done: d
    part 5, not done: e
2 of 5 parts are not done. What is left of them goes on as a work of another name, which `hivemind work open` writes down, with the words that asked for it as its `--request`.
"
    );
}

#[test]
fn the_place_of_what_is_left() {
    for (place, option) in [
        (r#""Lifts & Sons""#, "--organisation 'Lifts & Sons'"),
        ("null", "--without-organisation"),
    ] {
        let output =
            output_when_answered(COMPLETE, &format!(r#"{ONE_LEFT},"organisation":{place}"#));

        let line = output.lines().last().unwrap();
        assert!(
            line.contains(&format!("`hivemind work open {option}`")),
            "{line}"
        );
    }
}

#[test]
fn nothing_is_left() {
    for (beside, last) in [
        (
            r#","request":"r","parts":[{"text":"a","done":true},{"text":"b","done":true}]"#,
            "    part 2, done: b\n",
        ),
        (r#","request":"r""#, "    request: r\n"),
        ("", "  move-the-button\n"),
    ] {
        let output = output_when_answered(COMPLETE, beside);

        assert!(output.ends_with(last), "{output}");
    }
}

#[test]
fn another_command_while_parts_are_not_done() {
    const TWO_LEFT: &str = r#","request":"r","parts":[{"text":"a","done":false},{"text":"b","done":true},{"text":"c","done":false}]"#;
    let tick = Act {
        request: "",
        ..TICK
    };
    for act in [CLAIM, NOTE, tick, RELEASE] {
        let output = output_when_answered(act, TWO_LEFT);

        assert!(output.ends_with("    part 3, not done: c\n"), "{output}");
    }
}
