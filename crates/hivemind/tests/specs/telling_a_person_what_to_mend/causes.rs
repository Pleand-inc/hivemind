#![cfg(test)]

use super::{
    STARTUP, Spoil, has_a_file_in_the_place_of_the_records, has_no_id, has_no_key,
    has_no_settings_file, has_settings_with_a_key_that_does_not_exist,
    is_named_by_the_records_of_two_works, notice_in, said_after,
};
use crate::server::Reply;
use crate::session_on_the_record::EMPTY_LIST;
use crate::telling_a_session_its_works::Start;

#[test]
fn the_computer_cannot_ask() {
    let spoils: [Spoil; 6] = [
        has_no_settings_file,
        has_settings_with_a_key_that_does_not_exist,
        has_no_key,
        has_no_id,
        is_named_by_the_records_of_two_works,
        has_a_file_in_the_place_of_the_records,
    ];
    for spoil in spoils {
        let start = Start::of_a_computer_that_takes_no_work();
        let mut hook = start.hook();
        spoil(&start, &mut hook);

        let said = said_after(STARTUP, &mut hook);

        let cause = notice_in(&said.to_the_person.unwrap()).cause;
        assert_eq!(start.said(), [""; 0], "{cause}");
    }
}

#[test]
fn the_works_were_read() {
    const HOLDS_A_WORK: &str = r#"{"yours":[{"name":"move-the-button"}],"others":[],"free":[]}"#;
    for list in [EMPTY_LIST, HOLDS_A_WORK] {
        let start = Start::refused_with(401);
        notice_in(
            &said_after(STARTUP, &mut start.hook())
                .to_the_person
                .unwrap(),
        );
        start.is_answered_by(Reply::of(200, list));

        let said = said_after(STARTUP, &mut start.hook());

        assert_eq!(said.to_the_person, None, "{list}");
    }
}
