#![cfg(test)]

use hivemind_rules::{Act, act_beside_the_process, act_without_the_process};

#[test]
fn a_heartbeat_is_due_when_60_seconds_have_gone_by_one_of_the_clocks() {
    for (gone, gone_by_the_day, act) in [
        (0, 0, Act::Wait),
        (59, 59, Act::Wait),
        (60, 59, Act::SendAHeartbeat),
        (59, 60, Act::SendAHeartbeat),
        (60, 0, Act::SendAHeartbeat),
        (3, 7_200, Act::SendAHeartbeat),
        (u64::MAX, u64::MAX, Act::SendAHeartbeat),
    ] {
        assert_eq!(
            act_beside_the_process(gone, gone_by_the_day),
            act,
            "{gone} and {gone_by_the_day}"
        );
    }
}

#[test]
fn the_third_look_that_finds_no_process_tells_the_end() {
    for (looks_without_it, act) in [
        (0, Act::Wait),
        (1, Act::Wait),
        (2, Act::Wait),
        (3, Act::TellTheEnd),
        (4, Act::TellTheEnd),
        (u64::MAX, Act::TellTheEnd),
    ] {
        assert_eq!(
            act_without_the_process(looks_without_it, true, 0),
            act,
            "{looks_without_it}"
        );
    }
}

#[test]
fn a_watcher_ends_when_nothing_is_to_be_told_or_it_tried_five_times() {
    for (has_to_tell, tries, act) in [
        (false, 0, Act::End),
        (true, 4, Act::TellTheEnd),
        (true, 5, Act::End),
        (true, u64::MAX, Act::End),
    ] {
        assert_eq!(act_without_the_process(3, has_to_tell, tries), act);
    }
}

#[test]
fn a_watcher_does_not_end_before_the_third_look_that_finds_no_process() {
    for looks_without_it in [0, 1, 2] {
        for (has_to_tell, tries) in [(false, 0), (true, 5)] {
            assert_eq!(
                act_without_the_process(looks_without_it, has_to_tell, tries),
                Act::Wait
            );
        }
    }
}
