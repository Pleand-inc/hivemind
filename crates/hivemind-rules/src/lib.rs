#![no_std]

#[must_use]
pub fn is_time_for_a_start(held: u64, gone: u64, gone_by_the_day: u64) -> bool {
    let start = 30;
    if held < start {
        return false;
    }
    let latest = held - start;
    gone <= latest && gone_by_the_day <= latest
}

pub const WAIT: u8 = 0;
pub const SEND_A_HEARTBEAT: u8 = 1;
pub const TELL_THE_END: u8 = 2;
pub const END: u8 = 3;

#[must_use]
pub fn act_beside_the_process(gone: u64, gone_by_the_day: u64) -> u8 {
    let from_one_heartbeat_to_the_next = 60;
    if gone >= from_one_heartbeat_to_the_next || gone_by_the_day >= from_one_heartbeat_to_the_next {
        SEND_A_HEARTBEAT
    } else {
        WAIT
    }
}

#[must_use]
pub fn act_without_the_process(looks_without_it: u64, has_to_tell: bool, tries: u64) -> u8 {
    if looks_without_it < 3 {
        return WAIT;
    }
    if has_to_tell && tries < 5 {
        TELL_THE_END
    } else {
        END
    }
}

#[must_use]
pub fn is_the_process(runs: bool, began_then: u64, began_now: u64) -> bool {
    runs && began_then == began_now
}
