#![cfg(test)]

use super::{STARTUP, notice_after, said_after};
use crate::companions::{OpenSession, hook_on};
use crate::hook_of_claude_code::ATTENDED;
use crate::session_on_the_record::PRINTED;
use crate::telling_a_session_its_works::{Start, assert_says_that_no_works_were_read};
use crate::work::W;

#[test]
fn sessions_that_nobody_attends() {
    let start = Start::without_a_key();
    let in_the_cloud = [("CLAUDE_CODE_REMOTE", "true"), (ATTENDED, "1")];
    for mut hook in [start.hook_of_the_session_of_w(), {
        let mut hook = start.hook();
        hook.envs(in_the_cloud);
        hook
    }] {
        let said = said_after(STARTUP, &mut hook);

        assert_eq!(said.to_the_person, None);
        assert_eq!(said.to_the_session, None);
    }

    start
        .session
        .computer
        .holds_the_id_of_a_session_of(W, PRINTED);
    let said = said_after(STARTUP, &mut start.hook_of_the_session_of_w());

    assert_eq!(said.to_the_person, None);
    let (_, line_without_the_works) = said
        .to_the_session
        .as_deref()
        .unwrap()
        .split_once('\n')
        .unwrap();
    assert_says_that_no_works_were_read(line_without_the_works, &[&start.key_file()]);
}

#[test]
fn sessions_that_a_person_opened() {
    let start = Start::without_a_key();
    let computer = &start.session.computer;
    computer.holds_the_id_of_a_session_of(W, PRINTED);

    let through_a_bridge =
        OpenSession::with_the_arguments(&["--sdk-url", "https://bridge.example/s/1"]);
    let mut hook = hook_on(computer, &through_a_bridge.process);
    notice_after(STARTUP, hook.env(ATTENDED, "0"));

    notice_after(STARTUP, start.hook_of_the_session_of_w().env(ATTENDED, "1"));
}
