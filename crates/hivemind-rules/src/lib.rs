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
