use std::time::SystemTime;

use crate::last_round::LastRound;
use crate::own_folder::OwnFolder;
use crate::round::Rounds;
use crate::run_of_a_check::{folder_of_the_checks, run_of_this_computer};
use crate::settings;

const LOCK_OF_THE_ROUNDS: &str = "round.lock";

fn is_to_have_one_taken(rounds: &Rounds, last: &LastRound, now: SystemTime) -> bool {
    last.is_over_at(now)
        && settings::of_this_computer(&rounds.own).is_ok_and(|settings| {
            let is_busy = (rounds.load)().is_some_and(|load| load.is_as_high_as(settings.load));
            !settings.checks.is_empty() && !is_busy
        })
        && rounds.hivemind.is_file()
}

fn begins_a_round_before_any_other_session(checks: &OwnFolder, now: SystemTime) -> bool {
    let Ok(Some(_held_until_the_round_is_written)) = checks.lock_unless_held(LOCK_OF_THE_ROUNDS)
    else {
        return false;
    };
    let last = LastRound::on_this_computer(checks);
    last.is_over_at(now)
        && last
            .followed_by_one_that_began_at(now)
            .write(checks)
            .is_ok()
}

pub fn have_a_check_taken(rounds: &Rounds, now: SystemTime) {
    let checks = folder_of_the_checks(&rounds.own);
    let last = LastRound::on_this_computer(&checks);
    let run = run_of_this_computer(&rounds.own);
    if !is_to_have_one_taken(rounds, &last, now)
        || run.holds_its_lock().unwrap_or(true)
        || !begins_a_round_before_any_other_session(&checks, now)
    {
        return;
    }
    match run.start(&rounds.hivemind, &["check", "take"]) {
        Ok(()) | Err(_) => {}
    }
}
