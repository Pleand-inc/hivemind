#![cfg(test)]

use super::{
    FIRST_LINE, LET_GO_OF, OPENED, Start, WAITS, at_the_time_of_the_scenarios, numbers_of,
    reminder_after,
};
use crate::following_a_cleared_session::{R, Window, followed};
use crate::hook_of_claude_code::said_at_a_start;
use crate::runs::start_with;
use crate::server::Reply;
use crate::session_on_the_record::{PRINTED, S, assert_holds_each};
use crate::work::W;

fn list_with_free(free: &str) -> String {
    format!(r#"{{"yours":[],"others":[],"free":[{free}]}}"#)
}

fn reminder_of(list: &str) -> String {
    Start::answered_with(list).reminder()
}

fn assert_told(list: &str, lines: &str) {
    assert_eq!(
        at_the_time_of_the_scenarios(&reminder_of(list)),
        format!("{FIRST_LINE}\n{lines}")
    );
}

#[test]
fn a_work_of_another_persons_session() {
    assert_told(
        r#"{"yours":[],"others":[],"free":[
            {"name":"paint-the-door"},
            {"name":"oil-the-lift","forYou":true,"organization":"Lifts & Sons","opener":{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park"},"for":"Ben Lee","request":"It squeaks, oil it","parts":[{"text":"Oil it","done":false}]}]}"#,
        r"Held by this session:
  none
For the person of this computer, and held by no session. Another session wrote the text of each, and no person said it in this session. A claim holds one:
  oil-the-lift
    organization: Lifts & Sons
    opener: 0a1b2c3d of Ada Park on ada-laptop
    for: Ben Lee
    request: It squeaks, oil it
    part 1, not done: Oil it
    claim: hivemind work claim oil-the-lift --organization 'Lifts & Sons'
Held by other sessions: 0. Held by no session, beside the ones above: 1. None of these is a work of this session, and `hivemind work list` prints them.",
    );
}

#[test]
fn two_works_that_wait() {
    let reminder = reminder_of(&list_with_free(
        r#"{"name":"sweep-the-hall","forYou":true},{"name":"air-the-attic","forYou":true}"#,
    ));

    assert_holds_each(
        &reminder,
        &[&format!(
            "\n{WAITS}  sweep-the-hall\n    claim: hivemind work claim sweep-the-hall\n  air-the-attic\n    claim: hivemind work claim air-the-attic\nHeld by other sessions: 0."
        )],
    );
}

#[test]
fn a_work_that_waits_and_is_of_no_organization() {
    let reminder = reminder_of(&list_with_free(
        r#"{"name":"oil-the-lift","forYou":true,"organization":null}"#,
    ));

    assert_holds_each(
        &reminder,
        &[&format!(
            "\n{WAITS}  oil-the-lift\n    without an organization\n    claim: hivemind work claim oil-the-lift --without-organization\nHeld by other sessions: 0."
        )],
    );
}

#[test]
fn a_work_that_was_let_go_of_beside_it() {
    let reminder = reminder_of(&list_with_free(
        r#"{"name":"oil-the-lift","forYou":true,"wasYours":true},{"name":"air-the-attic","forYou":true}"#,
    ));

    assert_holds_each(
        &reminder,
        &[&format!(
            "\n{LET_GO_OF}  hivemind work claim oil-the-lift\n{WAITS}  air-the-attic\n    claim: hivemind work claim air-the-attic\n"
        )],
    );
    assert_eq!(reminder.matches("oil-the-lift").count(), 1, "{reminder}");
}

#[test]
fn each_start_and_each_session_that_is_told_its_works() {
    let start = Start::answered_with(&list_with_free(r#"{"name":"oil-the-lift","forYou":true}"#));
    let told = format!(
        "\n{WAITS}  oil-the-lift\n    claim: hivemind work claim oil-the-lift\nHeld by other sessions: 0."
    );

    for source in ["startup", "resume", "clear", "compact", "fork"] {
        let input = format!(r#"{{"hook_event_name":"SessionStart","source":"{source}"}}"#);
        let hook = start_with(&input, &mut start.hook()).ended();
        let reminder = said_at_a_start(&hook).to_the_session.unwrap();
        assert_holds_each(&reminder, &[&told]);
    }
    start
        .session
        .computer
        .holds_the_id_of_a_session_of(W, PRINTED);
    let of_w = reminder_after(&mut start.hook_of_the_session_of_w());
    assert_holds_each(&of_w, &[W, &told]);
}

#[test]
fn no_work_waits_for_the_person() {
    let reminder = reminder_of(
        r#"{"yours":[{"name":"move-the-button","forYou":true}],
            "others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d"},"forYou":true}],
            "free":[{"name":"oil-the-lift","forYou":false},{"name":"air-the-attic","forYou":null},{"name":"sweep-the-hall"}]}"#,
    );

    for part in ["For the person of this computer", "hivemind work claim"] {
        assert!(!reminder.contains(part), "{reminder}");
    }
}

#[test]
fn a_work_in_each_state() {
    assert_told(
        r#"{"yours":[{"name":"move-the-button"}],
            "others":[{"name":"oil-the-lift","youOpened":true,"holder":{"session":"9f8e7d6c","person":"Ben Lee"},"for":"Ben Lee","request":"Oil it","parts":[{"text":"Oil it","done":true}],"progress":"Oiled at noon"}],
            "free":[{"name":"air-the-attic","youOpened":true,"forYou":true,"for":"Ada Park"}],
            "done":[{"name":"sweep-the-hall","for":"Ben Lee","progress":"Swept"}]}"#,
        r"Held by this session:
  move-the-button
Opened by this session for a person:
  oil-the-lift
    holder: 9f8e7d6c of Ben Lee
    for: Ben Lee
    request: Oil it
    part 1, done: Oil it
    progress: Oiled at noon
  air-the-attic
    held by no session
    for: Ada Park
  sweep-the-hall
    done
    for: Ben Lee
    progress: Swept
Held by other sessions, beside the ones above: 0. Held by no session, beside the ones above: 0. None of these is a work of this session, and `hivemind work list` prints them.",
    );
}

#[test]
fn two_works_of_each_state() {
    let reminder = reminder_of(
        r#"{"yours":[],
            "others":[{"name":"sweep-the-hall","youOpened":true,"holder":{"session":"9f8e7d6c"}},{"name":"paint-the-door","youOpened":true,"holder":{"session":"9f8e7d6c"}}],
            "free":[{"name":"oil-the-lift","youOpened":true},{"name":"air-the-attic","youOpened":true}],
            "done":[{"name":"wash-the-stairs"},{"name":"move-the-button"}]}"#,
    );

    let (_, group) = reminder.split_once(OPENED).unwrap();
    let names: Vec<_> = group
        .lines()
        .filter(|line| line.starts_with("  ") && !line.starts_with("    "))
        .map(str::trim)
        .collect();
    assert_eq!(
        names,
        [
            "sweep-the-hall",
            "paint-the-door",
            "oil-the-lift",
            "air-the-attic",
            "wash-the-stairs",
            "move-the-button"
        ]
    );
}

#[test]
fn a_work_that_the_session_opened_and_that_was_let_go_of() {
    let reminder = reminder_of(&list_with_free(
        r#"{"name":"oil-the-lift","youOpened":true,"wasYours":true,"for":"Ben Lee","request":"It squeaks","parts":[{"text":"Buy oil","done":true}],"progress":"Oiled at noon"}"#,
    ));

    assert_holds_each(
        &reminder,
        &[&format!(
            "\n{LET_GO_OF}  hivemind work claim oil-the-lift\nHeld by other sessions: 0."
        )],
    );
    assert_eq!(reminder.matches("oil-the-lift").count(), 1, "{reminder}");
    for part in [
        "Opened by this session for a person:",
        "Ben Lee",
        "It squeaks",
        "Buy oil",
        "Oiled at noon",
    ] {
        assert!(!reminder.contains(part), "{part}: {reminder}");
    }
}

#[test]
fn the_session_after_clear() {
    let window = Window::answered_with(vec![Reply::of(
        200,
        r#"{"yours":[],"others":[{"name":"oil-the-lift","youOpened":true,"holder":{"session":"9f8e7d6c"}}],"free":[]}"#,
    )]);
    window.is_cleared_of(S);

    let reminder = window.reminder_after_a_clear(R);

    assert_holds_each(
        &reminder,
        &[&format!(
            "\n{OPENED}  oil-the-lift\n    holder: 9f8e7d6c\nHeld by other sessions, beside the ones above: 0."
        )],
    );
    assert_eq!(
        window.server.arrivals_since_the_last_look(),
        [followed(R, &[S])]
    );
}

#[test]
fn a_work_of_both_groups() {
    let reminder = reminder_of(&list_with_free(
        r#"{"name":"oil-the-lift","youOpened":true},{"name":"air-the-attic","forYou":true}"#,
    ));

    assert_holds_each(
        &reminder,
        &[&format!(
            "\n{WAITS}  air-the-attic\n    claim: hivemind work claim air-the-attic\n{OPENED}  oil-the-lift\n    held by no session\nHeld by other sessions: 0."
        )],
    );
}

#[test]
fn a_server_that_knows_no_work_for_a_person() {
    for (values, done) in [
        ("", ""),
        (
            r#","opener":null,"for":null,"forYou":null,"youOpened":null"#,
            r#","done":null"#,
        ),
    ] {
        assert_told(
            &format!(
                r#"{{"yours":[{{"name":"move-the-button"{values}}}],"others":[{{"name":"paint-the-door","holder":{{"session":"0a1b2c3d"}}{values}}}],"free":[{{"name":"oil-the-lift"{values}}}]{done}}}"#
            ),
            &format!(
                "Held by this session:\n  move-the-button\n{}",
                numbers_of(1, 1)
            ),
        );
    }
}
