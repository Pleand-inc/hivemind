#![cfg(test)]

use hivemind_rules::is_time_for_a_start;

#[test]
fn a_start_needs_30_seconds_on_each_clock() {
    assert!(is_time_for_a_start(40, 10, 10));
    assert!(!is_time_for_a_start(40, 11, 10));
    assert!(!is_time_for_a_start(40, 10, 11));
}

#[test]
fn a_hold_of_less_than_30_seconds_has_no_time_for_a_start() {
    assert!(is_time_for_a_start(30, 0, 0));
    assert!(!is_time_for_a_start(29, 0, 0));
    assert!(!is_time_for_a_start(0, 0, 0));
}

#[test]
fn numbers_at_the_end_of_64_bits_do_not_wrap_around() {
    assert!(is_time_for_a_start(u64::MAX, u64::MAX - 30, 0));
    assert!(!is_time_for_a_start(u64::MAX, u64::MAX - 29, 0));
    assert!(!is_time_for_a_start(300, 0, u64::MAX));
}
