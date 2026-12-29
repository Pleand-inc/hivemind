#![cfg(test)]

use super::{COMPACTION, STARTUP, THE_KEY_IS_NOT_TAKEN, notice_after, notice_in, said_after};
use crate::companions::{OpenSession, hook_on, hook_with_a_closed_input_on};
use crate::hook_of_claude_code::said_at_a_start;
use crate::runs::ran_with;
use crate::session_on_the_record::{SESSION_OF_W, VARIABLE_OF_THE_SESSION};
use crate::telling_a_session_its_works::{Start, assert_says_that_no_works_were_read};

#[test]
fn each_thing_that_brings_a_start() {
    let start = Start::refused_with(401);
    for beside in [
        r#","source":"startup""#,
        r#","source":"resume""#,
        r#","source":"clear""#,
        r#","source":"fork""#,
        r#","source":"morning""#,
        r#","source":7"#,
        "",
    ] {
        let input = format!(r#"{{"hook_event_name":"SessionStart"{beside}}}"#);

        let notice = notice_after(&input, &mut start.hook());

        assert_eq!(notice.cause, THE_KEY_IS_NOT_TAKEN, "{input}");
    }

    let mut with_a_closed_input =
        hook_with_a_closed_input_on(&start.session.computer, &start.open.process);
    let said = said_at_a_start(&ran_with(&mut with_a_closed_input));
    assert_eq!(
        notice_in(&said.to_the_person.unwrap()).cause,
        THE_KEY_IS_NOT_TAKEN
    );
}

#[test]
fn a_compaction() {
    for start in [Start::without_a_key(), Start::refused_with(401)] {
        let said = said_after(COMPACTION, &mut start.hook());

        assert_eq!(said.to_the_person, None);
        assert_says_that_no_works_were_read(&said.to_the_session.unwrap(), &[]);
    }
}

#[test]
fn three_starts_in_a_row() {
    let start = Start::without_a_key();
    let second = OpenSession::new();
    let mut hook_of_the_second = hook_on(&start.session.computer, &second.process);
    hook_of_the_second.env(VARIABLE_OF_THE_SESSION, SESSION_OF_W);

    for mut hook in [start.hook(), hook_of_the_second, start.hook()] {
        notice_after(STARTUP, &mut hook);
    }
}
