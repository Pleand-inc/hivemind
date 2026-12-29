#![cfg(test)]

use super::{HOLDS_MOVE_THE_BUTTON, Start, list_of, reminder_after};
use crate::companions::hook_of;
use crate::hook_of_claude_code::{
    a_hivemind_whose_companion_is_slow, assert_done, assert_says_that_the_session_takes_no_work,
    one_companion_of, said_at_a_start,
};
use crate::processes::is_running;
use crate::runs::ran_with;
use crate::session_on_the_record::{PRINTED, assert_holds_each};
use crate::work::W;

fn start_while_remind_is(value: &str) -> Start {
    let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    start
        .session
        .computer
        .replace_in_the_settings(r#""take""#, &format!(r#""remind":{value},"take""#));
    start
}

#[test]
fn the_telling_is_off() {
    let start = start_while_remind_is("false");
    let computer = &start.session.computer;
    computer.holds_the_id_of_a_session_of(W, PRINTED);

    for mut hook in [start.hook(), start.hook_of_the_session_of_w()] {
        let hook = ran_with(&mut hook);

        assert_done(&hook);
        assert_eq!(hook.output, "");
    }

    assert!(is_running(&one_companion_of(&start.open, computer)));
    assert_eq!(start.said(), [""; 0]);
}

#[test]
fn the_companion_does_not_begin_while_the_telling_is_off() {
    let start = start_while_remind_is("false");
    let hivemind = a_hivemind_whose_companion_is_slow(&start.session.agent);
    let mut hook = hook_of(&hivemind, &start.session.computer, &start.open.process);

    let hook = ran_with(&mut hook);

    let said = said_at_a_start(&hook);
    assert_says_that_the_session_takes_no_work(&said.to_the_person.unwrap());
    assert!(
        !hook.output.contains("additionalContext"),
        "{}",
        hook.output
    );
}

#[test]
fn the_telling_is_on() {
    let start = start_while_remind_is("true");

    let reminder = reminder_after(&mut start.hook());

    assert_holds_each(&reminder, &["\n  move-the-button\n"]);
}
