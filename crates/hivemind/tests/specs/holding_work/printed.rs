#![cfg(test)]

use crate::server::Reply;
use crate::session_on_the_record::{
    CLAIM, COMPLETE, EACH_BUT_RELEASE, NAME, NOTE, NOTE_WITH_A_BRANCH, OPEN, REQUEST, START,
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
    let session = SessionOnTheRecord::with(EACH_BUT_RELEASE.map(|act| act.done_with(WORK)).into());
    for (act, line) in [
        (START, "Held by this session:"),
        (OPEN, "Held by no session:"),
        (CLAIM, "Held by this session:"),
        (REQUEST, "Held by this session:"),
        (TICK, "Held by this session:"),
        (UNTICK, "Held by this session:"),
        (NOTE, "Held by this session:"),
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
fn a_note_that_is_two_requests() {
    const BRANCH: &str = r#","branches":[{"repository":"engine","name":"feat/move"}]"#;
    let session = SessionOnTheRecord::with(vec![
        NOTE.done_with(BRANCH),
        NOTE.done_with(&format!(r#","progress":"Half of it"{BRANCH}"#)),
    ]);

    let ran = session.runs(NOTE_WITH_A_BRANCH.words());

    assert_done(&ran);
    assert_eq!(
        ran.output,
        "Held by this session:\n  move-the-button\n    progress: Half of it\n    branch: engine:feat/move\n"
    );
}

#[test]
fn a_part_that_is_marked() {
    let session = SessionOnTheRecord::with(vec![TICK.done_with_the_request(
        r#","what":"Move the button","request":"Move it, and look at the phone","parts":[{"text":"Move it","done":false},{"text":"Look at the phone","done":true}]"#,
    )]);

    let ran = session.runs(["tick", NAME, "2"]);

    assert_done(&ran);
    assert_eq!(
        ran.output,
        r"Held by this session:
  move-the-button
    request: Move it, and look at the phone
    part 1, not done: Move it
    part 2, done: Look at the phone
    what: Move the button
"
    );
}

#[test]
fn the_person_that_the_server_names() {
    let answer = OPEN
        .answer_with(
            r#","what":"Oil the lift","request":"Oil it","for":"Ben Lee","opener":{"session":"f06b9564"}"#,
        )
        .replace(NAME, "oil-the-lift");
    let session = SessionOnTheRecord::with(vec![Reply::of(200, &answer)]);

    let ran = session.runs([
        "add",
        "oil-the-lift",
        "--what",
        "Oil the lift",
        "--request",
        "Oil it",
        "--for",
        "ben",
    ]);

    assert_done(&ran);
    assert_eq!(
        ran.output,
        r"Held by no session:
  oil-the-lift
    for: Ben Lee
    request: Oil it
    what: Oil the lift
"
    );
}

#[test]
fn a_person_and_an_opener_in_the_answer_to_another_command() {
    const BESIDE: &str =
        r#","what":"Oil the lift","for":"Ben Lee","opener":{"session":"0a1b2c3d"}"#;
    for (act, line) in [
        (CLAIM, "Held by this session:"),
        (OPEN, "Held by no session:"),
    ] {
        let ran = SessionOnTheRecord::with(vec![act.done_with(BESIDE)]).runs(act.words());

        assert_done(&ran);
        assert_eq!(
            ran.output,
            format!("{line}\n  {NAME}\n    what: Oil the lift\n")
        );
    }
    for act in [START, REQUEST, TICK, UNTICK, NOTE, COMPLETE] {
        let ran = SessionOnTheRecord::with(vec![act.done_with(BESIDE)]).runs(act.words());

        assert_done(&ran);
        for label in ["for:", "opener:"] {
            assert!(!ran.output.contains(label), "{act:?}: {}", ran.output);
        }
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
