#![cfg(test)]

use std::fs::File;
use std::path::Path;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hivemind::accompanied_session::AccompaniedSession;
use hivemind::last_round::LastRound;
use hivemind::load::Load;
use hivemind::moment::Moment;
use hivemind::round::Rounds;

use crate::companions::OpenSession;
use crate::computer::{PROGRAM, give, mode_of};
use crate::processes::{LONGEST_WAIT, wait_until};
use crate::session::Session;

const SECONDS_OF_THE_DAY_OF_THE_ROUNDS: u64 = 1_800_000_000;
const DID_NOT_END: &str = "did not end yet";
const BEFORE_IT_IS_WRITTEN_INTO: u32 = 0o755;

pub struct TimedRounds {
    pub session: Session,
    rounds: Rounds,
    _open: OpenSession,
}

fn time_at(second: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(SECONDS_OF_THE_DAY_OF_THE_ROUNDS + second)
}

pub fn moment_at(second: u64) -> Moment {
    Moment {
        by_the_day: time_at(second),
        ..Moment::now()
    }
}

impl TimedRounds {
    pub fn of(session: Session) -> Self {
        Self::of_the_program(Path::new(PROGRAM), session)
    }

    pub fn of_the_program(hivemind: &Path, session: Session) -> Self {
        let open = OpenSession::new();
        Self {
            rounds: Rounds {
                own: session.computer.own(),
                session: AccompaniedSession {
                    process: open.process.clone(),
                    started_by: None,
                    lock_of_the_companion: File::open(PROGRAM).unwrap(),
                },
                hivemind: hivemind.to_owned(),
                load: || None,
            },
            session,
            _open: open,
        }
    }

    pub const fn have_the_load(&mut self, load: fn() -> Option<Load>) {
        self.rounds.load = load;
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

    pub fn holds_the_lock_of_the_run_while_it_writes_the_end_of_a_round_at(
        &self,
        second: u64,
    ) -> bool {
        let computer = &self.session.computer;
        let (seen, was_held) = channel();
        thread::scope(|scope| {
            let the_time_is_asked_at_the_end = || {
                if computer.text_of_the_last_round().contains(DID_NOT_END) {
                    let folder = File::open(computer.folder()).unwrap();
                    folder.lock().unwrap();
                    give(&computer.folder(), BEFORE_IT_IS_WRITTEN_INTO);
                    let seen = seen.clone();
                    scope.spawn(move || {
                        wait_until("the writing of the end", || {
                            mode_of(&computer.folder()) != BEFORE_IT_IS_WRITTEN_INTO
                        });
                        let is_held = computer.own().holds_a_lock("lock").unwrap();
                        seen.send(is_held).unwrap();
                        folder.unlock().unwrap();
                    });
                }
                moment_at(second)
            };
            self.rounds.look(&the_time_is_asked_at_the_end);
        });
        was_held.recv_timeout(LONGEST_WAIT).unwrap()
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
