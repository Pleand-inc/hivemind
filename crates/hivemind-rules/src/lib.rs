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

#[must_use]
pub fn is_time_for_a_round(ended: u64, pause: u64, now: u64) -> bool {
    let was_set_back = now < ended;
    if was_set_back {
        return true;
    }
    now - ended >= pause
}

#[must_use]
pub fn pause_after_failures(failed_in_a_row: u64) -> u64 {
    if failed_in_a_row == 0 {
        return 30;
    }
    if failed_in_a_row == 1 {
        return 60;
    }
    if failed_in_a_row == 2 {
        return 120;
    }
    if failed_in_a_row == 3 {
        return 240;
    }
    300
}

#[must_use]
pub fn pause_with_the_server(own: u64, said: u64, start_failed: bool) -> u64 {
    let shortest = 1;
    let longest = 3_600;
    let mut pause = said;
    if said < shortest {
        pause = shortest;
    }
    if said > longest {
        pause = longest;
    }
    if start_failed && pause < own {
        pause = own;
    }
    pause
}

#[must_use]
pub fn has_room(at_work: u64, concurrent: u64) -> bool {
    at_work < concurrent
}

pub const NOTHING: u8 = 0;
pub const ALLOW: u8 = 1;
pub const DENY: u8 = 2;

#[must_use]
pub fn decision_on(answer: u8, cut: bool, is_open: bool) -> u8 {
    if is_open {
        if answer == DENY {
            return DENY;
        }
        if cut {
            return NOTHING;
        }
        if answer == ALLOW {
            return ALLOW;
        }
    }
    NOTHING
}
