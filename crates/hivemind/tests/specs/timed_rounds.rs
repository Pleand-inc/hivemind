#![cfg(test)]

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hivemind::last_round::LastRound;
use hivemind::moment::Moment;
use hivemind::round::Rounds;

use crate::companions::OpenSession;
use crate::computer::PROGRAM;
use crate::session::Session;

const SECONDS_OF_THE_DAY_OF_THE_ROUNDS: u64 = 1_800_000_000;

pub struct TimedRounds {
    pub session: Session,
    rounds: Rounds,
    _open: OpenSession,
}

fn time_at(second: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(SECONDS_OF_THE_DAY_OF_THE_ROUNDS + second)
}

fn moment_at(second: u64) -> Moment {
    Moment {
        by_the_day: time_at(second),
        ..Moment::now()
    }
}

impl TimedRounds {
    pub fn of(session: Session) -> Self {
        let open = OpenSession::new();
        Self {
            rounds: Rounds {
                own: session.computer.own(),
                process: open.process.clone(),
                hivemind: PROGRAM.into(),
            },
            session,
            _open: open,
        }
    }

    pub fn makes_a_round_at(&self, second: u64) -> bool {
        self.session.computer.waits_until_no_run_is_at_work();
        let before = self.session.computer.text_of_the_last_round();
        self.rounds.look(&|| moment_at(second));
        self.session.computer.text_of_the_last_round() != before
    }

    pub fn look_while_another_round_ends_at(&self, second: u64) {
        let the_time_is_asked_after_the_first_reading = || {
            self.session
                .computer
                .holds_a_round_that_ended_at(time_at(second), 30);
            moment_at(second)
        };
        self.rounds.look(&the_time_is_asked_after_the_first_reading);
    }

    pub fn assert_that_rounds_are_followed_by_pauses_of(&self, pauses: &[u64]) {
        let mut second = 0;
        for pause in pauses {
            assert!(self.makes_a_round_at(second), "{pause}");
            let over = second + pause;
            let met = self.session.computer.text_of_the_last_round();
            assert!(!self.makes_a_round_at(over - 1), "{pause}: {met}");
            let last = LastRound::on_this_computer(&self.rounds.own);
            assert!(last.is_over_at(time_at(over)), "{pause}: {met}");
            second = over;
        }
    }
}
