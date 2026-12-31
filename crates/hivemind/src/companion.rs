use std::fmt;
use std::path::Path;
use std::time::Duration;

use nix::errno::Errno;

use crate::accompanied_session::AccompaniedSession;
use crate::detached::{self, Detached, collect_those_that_ended, detach};
use crate::ended_sessions;
use crate::leaving;
use crate::moment::Moment;
use crate::own_folder::{self, LockThatWasMade, OwnFolder};
use crate::process::Process;
use crate::round::{Look, Rounds};
use crate::rounds_of_the_checks::have_a_check_taken;
use crate::signs::Signs;
use crate::watch::{Clock, TIME_BETWEEN_LOOKS};

const FOLDER_OF_THE_LOCKS: &str = "companions";

#[derive(Debug)]
pub enum Failure {
    NoProcess(u32),
    NotDetached(Errno),
    NotLocked(own_folder::Failure),
    AccompaniedAlready(u32),
    LockNotRemoved(own_folder::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProcess(number) => {
                write!(formatter, "No process with the number {number} is there.")
            }
            Self::NotDetached(cause) => write!(
                formatter,
                "The companion could not leave the terminal: {cause}"
            ),
            Self::NotLocked(cause) | Self::LockNotRemoved(cause) => cause.fmt(formatter),
            Self::AccompaniedAlready(number) => write!(
                formatter,
                "The session of the process {number} has a companion already."
            ),
        }
    }
}

fn companion_of(process: &Process, own: &OwnFolder) -> Detached {
    Detached::known_by_its_lock(
        own.folder(FOLDER_OF_THE_LOCKS),
        &format!("{}-{}", process.number, process.began),
    )
}

pub fn process_with(number: u32) -> Result<Process, Failure> {
    Process::with_the_number(number).ok_or(Failure::NoProcess(number))
}

pub fn start(own: &OwnFolder, process: &Process, hivemind: &Path) -> Result<(), detached::Failure> {
    let started = companion_of(process, own).start(
        hivemind,
        &["session", "accompany", &process.number.to_string()],
    );
    match started {
        Err(detached::Failure::Ended(status)) if status.success() => Ok(()),
        Ok(()) | Err(_) => started,
    }
}

fn those_with_a_lock(own: &OwnFolder) -> Result<Vec<Detached>, own_folder::Failure> {
    Detached::all_with_a_lock_in(&own.folder(FOLDER_OF_THE_LOCKS))
}

pub fn count_of_those_that_run(own: &OwnFolder) -> Result<usize, own_folder::Failure> {
    those_with_a_lock(own)?
        .iter()
        .map(Detached::holds_its_lock)
        .try_fold(0, |count, runs| Ok(count + usize::from(runs?)))
}

pub fn end_each(own: &OwnFolder) -> Result<(), own_folder::Failure> {
    those_with_a_lock(own)?
        .iter()
        .map(Detached::remove_the_file_of_its_lock)
        .fold(Ok(()), Result::and)
}

pub fn begin_while_the_hook_wants_it(
    own: &OwnFolder,
    process: Process,
) -> Result<Option<AccompaniedSession>, Failure> {
    detach().map_err(Failure::NotDetached)?;
    let lock = companion_of(&process, own)
        .lock_that_was_made()
        .map_err(Failure::NotLocked)?;
    match lock {
        LockThatWasMade::Taken(lock_of_the_companion) => Ok(Some(AccompaniedSession {
            started_by: process.parent(),
            process,
            lock_of_the_companion,
        })),
        LockThatWasMade::IsHeld => Err(Failure::AccompaniedAlready(process.number)),
        LockThatWasMade::IsGone => Ok(None),
    }
}

fn let_go_of_the_works_when_it_was_archived(rounds: &Rounds) {
    let Rounds { own, session, .. } = rounds;
    let noted = ended_sessions::that_ended_in(&session.process, own);
    let was_archived = session.ended_before_the_one_that_started_it();
    match ended_sessions::take_away_that_of(&session.process, own) {
        Ok(()) | Err(_) => {}
    }
    if let Some(archived) = noted.filter(|_| was_archived) {
        match leaving::tell_that_it_was_archived(&archived, &session.process, own) {
            Ok(()) | Err(_) => {}
        }
    }
}

pub fn accompany(
    rounds: &Rounds,
    clock: &Clock<impl Fn() -> Moment, impl Fn(Duration)>,
) -> Result<(), Failure> {
    let session = &rounds.session;
    let mut signs = Signs::before_the_first(rounds.own.clone());
    while session.goes_on() {
        collect_those_that_ended();
        match rounds.look(&clock.now) {
            Look::GoesOn => {
                have_a_check_taken(rounds, (clock.now)().by_the_day);
                signs.look(session, &clock.now);
                (clock.pause)(TIME_BETWEEN_LOOKS);
            }
            Look::IsOfTheSessionOfAWork | Look::IsNoLongerWanted => break,
        }
    }
    if session.has_ended() {
        signs.tell_the_end(session, &clock.now);
        if ended_sessions::that_ended_in(&session.process, &rounds.own).is_some() {
            (clock.pause)(TIME_BETWEEN_LOOKS);
            let_go_of_the_works_when_it_was_archived(rounds);
        }
    }
    if session.lost_its_companion() {
        Ok(())
    } else {
        companion_of(&session.process, &rounds.own)
            .remove_the_file_of_its_lock()
            .map_err(Failure::LockNotRemoved)
    }
}
