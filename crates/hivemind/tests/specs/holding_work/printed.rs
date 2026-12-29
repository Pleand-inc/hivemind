#![cfg(test)]

use crate::session_on_the_record::{
    CLAIM, COMPLETE, EACH_THAT_WRITES, NAME, NOTE, OPEN, RELEASE, REQUEST, START,
    SessionOnTheRecord, TICK, UNTICK, assert_done,
};

#[test]
fn what_a_command_prints() {
    let session =
        SessionOnTheRecord::with(vec![CLAIM.done_with(
            r#","what":"Move the button to the left","next":"Look at the phone""#,
        )]);

    let ran = session.runs(CLAIM.words());

    assert_done(&ran);
    assert_eq!(
        ran.output,
        "Held by this session:\n  move-the-button\n    what: Move the button to the left\n    next: Look at the phone\n"
    );
}

#[test]
fn the_line_of_each_command() {
    const WORK: &str = r#","what":"Move the button to the left","branches":[{"repository":"engine","name":"feat/move"}]"#;
    let session = SessionOnTheRecord::with(EACH_THAT_WRITES.map(|act| act.done_with(WORK)).into());
    for (act, line) in [
        (START, "Held by this session:"),
        (OPEN, "Held by no session:"),
        (CLAIM, "Held by this session:"),
        (REQUEST, "Held by this session:"),
        (TICK, "Held by this session:"),
        (UNTICK, "Held by this session:"),
        (NOTE, "Held by this session:"),
        (RELEASE, "Held by no session:"),
        (COMPLETE, "Completed:"),
    ] {
        let ran = session.runs(act.words());

        assert_done(&ran);
        let of_a_request =
            |line: &&str| line.starts_with("    request: ") || line.contains("done: ");
        let others: Vec<_> = ran
            .output
            .lines()
            .filter(|line| !of_a_request(line))
            .collect();
        assert_eq!(
            others,
            [
                line,
                "  move-the-button",
                "    what: Move the button to the left",
                "    branch: engine:feat/move"
            ]
        );
    }
}

#[test]
fn a_work_that_this_session_began_before() {
    let session = SessionOnTheRecord::with(vec![
        START.done_with(r#","what":"Move the button to the left""#),
    ]);

    let ran = session.runs(["start", NAME, "--what", "Move it to the right"]);

    assert_done(&ran);
    assert!(ran.output.contains("what: Move the button to the left"));
    assert!(!ran.output.contains("Move it to the right"));
}
