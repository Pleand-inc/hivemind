#![cfg(test)]

use std::fs;

use super::{
    FIRST_LINE, HOLDS_PAINT_THE_DOOR, Start, assert_says_that_no_works_were_read,
    at_the_time_of_the_scenarios, line_on_w, list_of, numbers_of, reminder_after,
};
use crate::agent::TestAgent;
use crate::companions::hook_of;
use crate::computer::PROGRAM;
use crate::hook_of_claude_code::ATTENDED;
use crate::runs::{copy_of_hivemind_in, ran_with};
use crate::server::Reply;
use crate::session::Session;
use crate::session_on_the_record::{
    PRINTED, SESSION_OF_W, VARIABLE_OF_THE_SESSION, address_at_which_nothing_listens,
    assert_holds_each, command_in_the_session,
};
use crate::work::{ANOTHER_WORK, W};

fn started_for_w() -> Start {
    let start = Start::answered_with(&list_of(HOLDS_PAINT_THE_DOOR));
    start
        .session
        .computer
        .holds_the_id_of_a_session_of(W, PRINTED);
    start
}

fn with_paint_the_door_after(line: &str) -> String {
    let numbers = numbers_of(0, 0);
    format!("{line}\n{FIRST_LINE}\nHeld by this session:\n  paint-the-door\n{numbers}")
}

#[test]
fn the_session_of_a_work_whose_conversation_was_shortened() {
    let start = started_for_w();
    let computer = &start.session.computer;
    let address = start.session.server.address();
    computer.replace_in_the_settings(&address, &format!("{address}/hivemind"));

    let reminder = reminder_after(&mut start.hook_of_the_session_of_w());

    assert_eq!(
        at_the_time_of_the_scenarios(&reminder),
        with_paint_the_door_after(&line_on_w())
    );
    assert_eq!(start.said(), [format!("GET /hivemind/works?session={W} ")]);
}

#[test]
fn the_session_of_a_work_at_a_terminal() {
    let start = started_for_w();

    let reminder = reminder_after(start.hook_of_the_session_of_w().env(ATTENDED, "1"));

    assert_eq!(reminder.lines().next(), Some(line_on_w().as_str()));
    assert_eq!(start.said(), [format!("GET /works?session={W} ")]);
}

#[test]
fn the_session_of_a_work_while_the_server_cannot_be_reached() {
    let start = started_for_w();
    start.session.computer.replace_in_the_settings(
        &start.session.server.address(),
        &address_at_which_nothing_listens(),
    );

    let reminder = reminder_after(&mut start.hook_of_the_session_of_w());

    let (first, second) = reminder.split_once('\n').unwrap();
    assert_eq!(first, line_on_w());
    assert_says_that_no_works_were_read(second, &["no answer"]);
}

#[test]
fn the_work_of_the_session_ended() {
    for (command, word) in [("complete", "completed"), ("fail", "failed")] {
        for (reception, status) in [(204, 0), (500, 1)] {
            let session = Session::of_a_server_that_goes_on_after(
                vec![Reply::of(reception, "")],
                TestAgent::that_starts_a_session(),
            );
            session.computer.takes_no_work();
            session.computer.holds_the_id_of_a_session_of(W, PRINTED);
            let start = Start::on(session);
            start.is_answered_with(&list_of(HOLDS_PAINT_THE_DOOR));
            let computer = &start.session.computer;
            let ended = ran_with(&mut command_in_the_session(
                SESSION_OF_W,
                computer,
                [command, W],
            ));
            assert_eq!(ended.status, Some(status), "{}", ended.errors());

            let reminder = reminder_after(&mut start.hook_of_the_session_of_w());

            assert_eq!(
                at_the_time_of_the_scenarios(&reminder),
                with_paint_the_door_after(&format!(
                    "hivemind started this session for the work {W}, which ended as {word}. Nothing more is told of it. `'{PROGRAM}' work show {W}` prints what it asked."
                ))
            );
        }
    }
}

#[test]
fn a_record_with_the_whole_id_and_a_broken_one_beside_it() {
    let with_the_whole_id = started_for_w();
    with_the_whole_id
        .session
        .computer
        .holds_the_id_of_a_session_of(W, SESSION_OF_W);
    let beside_a_broken_one = started_for_w();
    let broken = beside_a_broken_one
        .session
        .computer
        .record_file(ANOTHER_WORK);
    fs::write(broken, "{").unwrap();

    for start in [with_the_whole_id, beside_a_broken_one] {
        let reminder = reminder_after(&mut start.hook_of_the_session_of_w());

        assert_eq!(reminder.lines().next(), Some(line_on_w().as_str()));
    }
}

#[test]
fn two_records_that_name_a_session_which_no_person_opened() {
    let start = started_for_w();
    start
        .session
        .computer
        .holds_the_id_of_a_session_of(ANOTHER_WORK, PRINTED);

    let reminder = reminder_after(&mut start.hook_of_the_session_of_w());

    assert_says_that_no_works_were_read(&reminder, &[W, ANOTHER_WORK]);
    assert_eq!(start.said(), [""; 0]);
}

#[test]
fn a_program_whose_path_holds_a_quote() {
    let start = started_for_w();
    let folder = start.session.computer.home().join("ada's");
    fs::create_dir(&folder).unwrap();
    let hivemind = copy_of_hivemind_in(&folder);
    let mut hook = hook_of(&hivemind, &start.session.computer, &start.open.process);
    hook.env(ATTENDED, "0")
        .env(VARIABLE_OF_THE_SESSION, SESSION_OF_W);

    let reminder = reminder_after(&mut hook);

    assert_holds_each(
        &reminder,
        &[&format!(r"/ada'\''s/hivemind' work show {W}`")],
    );
}
