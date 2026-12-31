use std::time::SystemTime;

use crate::last_round::LastRound;
use crate::round::Rounds;
use crate::run_of_a_check::{folder_of_the_checks, run_of_this_computer};
use crate::settings;

fn is_to_have_one_taken(rounds: &Rounds, last: &LastRound, now: SystemTime) -> bool {
    last.is_over_at(now)
        && settings::of_this_computer(&rounds.own).is_ok_and(|settings| {
            let is_busy = (rounds.load)().is_some_and(|load| load.is_as_high_as(settings.load));
            !settings.checks.is_empty() && !is_busy
        })
        && rounds.hivemind.is_file()
}

pub fn have_a_check_taken(rounds: &Rounds, now: SystemTime) {
    let checks = folder_of_the_checks(&rounds.own);
    let last = LastRound::on_this_computer(&checks);
    let run = run_of_this_computer(&rounds.own);
    if !is_to_have_one_taken(rounds, &last, now)
        || run.holds_its_lock().unwrap_or(true)
        || last
            .followed_by_one_that_began_at(now)
            .write(&checks)
            .is_err()
    {
        return;
    }
    match run.start(&rounds.hivemind, &["check", "take"]) {
        Ok(()) | Err(_) => {}
    }
}
