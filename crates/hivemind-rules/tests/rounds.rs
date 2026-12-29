#![cfg(test)]

use hivemind_rules::{has_room, is_time_for_a_round, pause_after_failures, pause_with_the_server};

#[test]
fn a_round_is_due_when_the_pause_after_the_last_one_is_over() {
    assert!(!is_time_for_a_round(100, 30, 100));
    assert!(!is_time_for_a_round(100, 30, 129));
    assert!(is_time_for_a_round(100, 30, 130));
    assert!(is_time_for_a_round(100, 30, 3_700));
}

#[test]
fn a_round_is_due_when_the_time_was_set_back_before_the_end_of_the_last_one() {
    assert!(is_time_for_a_round(100, 30, 99));
    assert!(is_time_for_a_round(u64::MAX, u64::MAX, 0));
}

#[test]
fn a_pause_at_the_end_of_64_bits_does_not_wrap_around() {
    assert!(!is_time_for_a_round(100, u64::MAX, u64::MAX));
}

#[test]
fn the_pause_grows_with_each_round_in_a_row_that_failed() {
    for (failed_in_a_row, pause) in [
        (0, 30),
        (1, 60),
        (2, 120),
        (3, 240),
        (4, 300),
        (5, 300),
        (u64::MAX, 300),
    ] {
        assert_eq!(
            pause_after_failures(failed_in_a_row),
            pause,
            "{failed_in_a_row}"
        );
    }
}

#[test]
fn the_server_names_a_pause_from_one_second_to_an_hour() {
    for (said, pause) in [
        (0, 1),
        (1, 1),
        (3_600, 3_600),
        (3_601, 3_600),
        (u64::MAX, 3_600),
    ] {
        assert_eq!(pause_with_the_server(300, said, false), pause, "{said}");
    }
}

#[test]
fn the_server_only_lengthens_the_pause_after_a_start_that_failed() {
    assert_eq!(pause_with_the_server(60, 1, true), 60);
    assert_eq!(pause_with_the_server(60, 60, true), 60);
    assert_eq!(pause_with_the_server(60, 600, true), 600);
}

#[test]
fn there_is_room_while_fewer_sessions_are_at_work_than_the_person_allows() {
    for (at_work, concurrent, room) in [
        (0, 1, true),
        (1, 1, false),
        (2, 1, false),
        (1, 2, true),
        (u64::MAX, 100, false),
    ] {
        assert_eq!(has_room(at_work, concurrent), room, "{at_work}");
    }
}
