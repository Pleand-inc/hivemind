#![cfg(test)]

use std::time::{Duration, SystemTime};

use super::{
    FIRST_LINE, HOLDS_MOVE_THE_BUTTON, HOLDS_PAINT_THE_DOOR, Start, at_the_time_of_the_scenarios,
    list_of, numbers_of, reminder_after, time_in,
};
use crate::companions::{OpenSession, hook_on, variables_of_a_hook};
use crate::computer::PROGRAM;
use crate::hook_of_claude_code::shown::second_named_by;
use crate::hook_of_claude_code::{ATTENDED, said_at_a_start};
use crate::runs::{ran_with, shell_on, start_with};
use crate::server::{Reply, Then, answer};
use crate::session_on_the_record::{
    S, VARIABLE_OF_THE_SESSION, assert_done, assert_holds_each, command_in_the_session,
};

const ANOTHER_SESSION: &str = "1d2c3b4a-0f1e-4d2c-8b3a-5e6f7a8b9c0d";
const ENTRY_OF_MOVE_THE_BUTTON: &str = "Held by this session:\n  move-the-button\n";
const WITH_A_CLOSED_INPUT: &str = r#"exec "$0" hook run <&-"#;

#[test]
fn a_session_that_holds_two_works() {
    let start = Start::answered_with(
        r#"{"yours":[
            {"name":"oil-the-lift"},
            {"name":"move-the-button","organisation":"Acme","request":"Move it, and look at the phone",
             "parts":[{"text":"Move it","done":true},{"text":"Look at the phone","done":false}],
             "what":"a","progress":"b","waits":"c","next":"d"}],
          "others":[
            {"name":"paint-the-door","holder":{"session":"0a1b2c3d"}},
            {"name":"air-the-attic","holder":{"session":"0a1b2c3d"}},
            {"name":"sweep-the-hall","holder":{"session":"4e5f6a7b"}}],
          "free":[{"name":"feed-the-cat"}]}"#,
    );

    let reminder = start.reminder();

    let numbers = numbers_of(3, 1);
    assert_eq!(
        at_the_time_of_the_scenarios(&reminder),
        format!(
            r"{FIRST_LINE}
Held by this session:
  oil-the-lift
  move-the-button
    organisation: Acme
    request: Move it, and look at the phone
    part 1, done: Move it
    part 2, not done: Look at the phone
    what: a
    progress: b
    waits: c
    next: d
{numbers}"
        )
    );
}

#[test]
fn a_session_that_holds_nothing() {
    let start = Start::answered_with(
        r#"{"yours":[],"others":[
            {"name":"paint-the-door","holder":{"session":"0a1b2c3d"}},
            {"name":"air-the-attic","holder":{"session":"0a1b2c3d"}}],"free":[]}"#,
    );

    let reminder = start.reminder();

    let numbers = numbers_of(2, 0);
    assert_eq!(
        at_the_time_of_the_scenarios(&reminder),
        format!("{FIRST_LINE}\nHeld by this session:\n  none\n{numbers}")
    );
}

#[test]
fn works_with_branches_and_without_an_organisation() {
    let start = Start::answered_with(&list_of(
        r#"{"name":"move-the-button","organisation":null,"branches":[{"repository":"engine","name":"feat/move","pullRequest":12}]}"#,
    ));
    let entry = "Held by this session:\n  move-the-button\n    without an organisation\n    branch: engine:feat/move #12\n";

    let reminder = start.reminder();
    let list = ran_with(&mut command_in_the_session(
        S,
        &start.session.computer,
        ["list"],
    ));

    assert_holds_each(&reminder, &[entry]);
    assert_done(&list);
    assert_holds_each(&list.output, &[entry]);
}

#[test]
fn an_answer_that_takes_its_time() {
    let start = Start::of_a_computer_that_takes_no_work();
    start.reminder();
    start.session.server.answers_each_list_with(Reply {
        at_once: Vec::new(),
        then: Then::After(
            Duration::from_secs(4),
            answer(200, &list_of(HOLDS_MOVE_THE_BUTTON)),
        ),
    });
    let began = SystemTime::now();

    let reminder = start.reminder();

    assert_holds_each(&reminder, &[ENTRY_OF_MOVE_THE_BUTTON]);
    let read = second_named_by(time_in(&reminder));
    assert!(read <= began + Duration::from_secs(1), "{reminder}");
    assert!(read + Duration::from_secs(1) > began, "{reminder}");
}

#[test]
fn each_thing_that_brings_a_start() {
    let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    let address = start.session.server.address();
    let computer = &start.session.computer;
    computer.replace_in_the_settings(&address, &format!("{address}/hivemind"));
    let sources = ["startup", "resume", "clear", "compact", "fork", "elsewhere"];

    for source in sources {
        let input = format!(r#"{{"hook_event_name":"SessionStart","source":"{source}"}}"#);
        let hook = start_with(&input, &mut start.hook()).ended();
        let reminder = said_at_a_start(&hook).to_the_session.unwrap();
        assert_holds_each(&reminder, &[ENTRY_OF_MOVE_THE_BUTTON]);
    }
    let mut through_a_shell = shell_on(computer, WITH_A_CLOSED_INPUT);
    through_a_shell
        .arg(PROGRAM)
        .envs(variables_of_a_hook(&start.open.process));
    let reminder = reminder_after(&mut through_a_shell);
    assert_holds_each(&reminder, &[ENTRY_OF_MOVE_THE_BUTTON]);

    assert_eq!(
        start.said(),
        vec![format!("GET /hivemind/works?session={S} "); sources.len() + 1]
    );
}

#[test]
fn the_session_after_clear() {
    let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    start.reminder();
    start.is_answered_with(&list_of(HOLDS_PAINT_THE_DOOR));

    let reminder = reminder_after(start.hook().env(VARIABLE_OF_THE_SESSION, ANOTHER_SESSION));

    assert_holds_each(&reminder, &["Held by this session:\n  paint-the-door\n"]);
    assert_eq!(
        start.said(),
        [S, ANOTHER_SESSION].map(|session| format!("GET /works?session={session} "))
    );
}

#[test]
fn a_session_through_a_bridge() {
    let start = Start {
        open: OpenSession::with_the_arguments(&["--sdk-url", "https://bridge.example/s/1"]),
        ..Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON))
    };

    let reminder = reminder_after(start.hook().env(ATTENDED, "0"));

    assert_holds_each(&reminder, &[ENTRY_OF_MOVE_THE_BUTTON]);
}

#[test]
fn a_computer_that_takes_no_work() {
    let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    let computer = &start.session.computer;
    let while_nothing_is_taken = start.reminder();
    let beside_a_companion = start.reminder();
    let folder = format!("{:?}", start.session.agent.folder());
    computer.replace_in_the_settings(&folder, r#""/nowhere/projects""#);
    let another = OpenSession::new();
    let without_the_folder = reminder_after(&mut hook_on(computer, &another.process));

    for reminder in [
        while_nothing_is_taken,
        beside_a_companion,
        without_the_folder,
    ] {
        assert_holds_each(&reminder, &[ENTRY_OF_MOVE_THE_BUTTON]);
    }
}
