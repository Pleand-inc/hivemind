#![cfg(test)]

use super::{STARTUP, cause_told_by, notice_after, said_after};
use crate::session_on_the_record::assert_holds_each;
use crate::telling_a_session_its_works::Start;

const THE_TELLING_IS_OFF: &str = r#""remind":false"#;

#[test]
fn the_telling_is_off() {
    for start in [Start::without_a_key(), Start::refused_with(401)] {
        start.has_in_its_settings(THE_TELLING_IS_OFF);

        let said = said_after(STARTUP, &mut start.hook());

        assert_eq!(said.to_the_person, None);
        assert_eq!(said.to_the_session, None);
    }
}

#[test]
fn the_telling_is_off_in_settings_that_cannot_be_used() {
    let start = Start::of_a_computer_that_takes_no_work();
    start.has_in_its_settings(&format!(r#"{THE_TELLING_IS_OFF},"takes":true"#));

    assert_holds_each(&cause_told_by(&mut start.hook()), &[r#""takes""#]);
}

#[test]
fn the_taking_is_off() {
    let start = Start::without_a_key();
    notice_after(STARTUP, &mut start.hook());

    start
        .session
        .computer
        .replace_in_the_settings(r#""take":false"#, r#""take":true"#);

    notice_after(STARTUP, &mut start.hook());
}
