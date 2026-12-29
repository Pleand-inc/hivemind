#![cfg(test)]

use super::{COMPACTION, STARTUP, notice_in, said_after};
use crate::companions::hook_of;
use crate::hook_of_claude_code::{
    a_hivemind_whose_companion_is_slow, assert_says_that_the_session_takes_no_work,
};
use crate::telling_a_session_its_works::Start;

fn told_to_the_person_without_a_companion_and_a_key(input: &str) -> String {
    let start = Start::without_a_key();
    let hivemind = a_hivemind_whose_companion_is_slow(&start.session.agent);
    let mut hook = hook_of(&hivemind, &start.session.computer, &start.open.process);

    said_after(input, &mut hook).to_the_person.unwrap()
}

#[test]
fn both_are_there() {
    let told = told_to_the_person_without_a_companion_and_a_key(STARTUP);

    let (on_the_companion, notice) = told.split_once('\n').unwrap();
    assert_says_that_the_session_takes_no_work(on_the_companion);
    notice_in(notice);
}

#[test]
fn a_compaction_leaves_the_line_on_the_companion_alone() {
    let told = told_to_the_person_without_a_companion_and_a_key(COMPACTION);

    assert_says_that_the_session_takes_no_work(&told);
}
