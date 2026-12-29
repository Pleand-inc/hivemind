use std::fmt;
use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use nix::errno::Errno;

use crate::detached::{self, Detached, collect_those_that_ended, detach};
use crate::moment::Moment;
use crate::own_folder::{self, OwnFolder};
use crate::process::Process;
use crate::take::LockOfTheRun;
use crate::watch::{Clock, TIME_BETWEEN_LOOKS};

const FOLDER_OF_THE_LOCKS: &str = "companions";
const FROM_ONE_ROUND_TO_THE_NEXT: Duration = Duration::from_secs(30);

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

enum Round {
    NotBegun,
    Ended,
    OfTheSessionOfAWork,
}

pub struct Companion {
    pub own: OwnFolder,
    pub process: Process,
    pub hivemind: PathBuf,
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
    companion_of(process, own).start(
        hivemind,
        &["session", "accompany", &process.number.to_string()],
    )
}

fn was_removed(file: &File) -> bool {
    file.metadata().is_ok_and(|found| found.nlink() == 0)
}

fn is_time_for_a_round(ended: &Moment, now: &Moment) -> bool {
    let gone = now.gone_since(ended);
    gone.on_the_steady_clock >= FROM_ONE_ROUND_TO_THE_NEXT
        || gone.by_the_day >= FROM_ONE_ROUND_TO_THE_NEXT
}

impl Companion {
    fn round(&self) -> Round {
        let Ok(lock) = LockOfTheRun::on_this_computer(self.own.clone()) else {
            return Round::NotBegun;
        };
        if lock.finds_a_work_whose_session_is(&self.process) {
            return Round::OfTheSessionOfAWork;
        }
        match lock.run(self.hivemind.clone()).end {
            Ok(()) | Err(_) => Round::Ended,
        }
    }

    pub fn accompany(
        &self,
        clock: &Clock<impl Fn() -> Moment, impl Fn(Duration)>,
    ) -> Result<(), Failure> {
        detach().map_err(Failure::NotDetached)?;
        let companion = companion_of(&self.process, &self.own);
        let held_until_the_end = companion
            .lock()
            .map_err(Failure::NotLocked)?
            .ok_or(Failure::AccompaniedAlready(self.process.number))?;
        let mut last_round_ended = None;
        while self.process.is_there() && !was_removed(&held_until_the_end) {
            collect_those_that_ended();
            if last_round_ended
                .as_ref()
                .is_none_or(|ended| is_time_for_a_round(ended, &(clock.now)()))
            {
                match self.round() {
                    Round::NotBegun => {}
                    Round::Ended => last_round_ended = Some((clock.now)()),
                    Round::OfTheSessionOfAWork => break,
                }
            }
            (clock.pause)(TIME_BETWEEN_LOOKS);
        }
        if was_removed(&held_until_the_end) {
            Ok(())
        } else {
            companion
                .remove_the_file_of_its_lock()
                .map_err(Failure::LockNotRemoved)
        }
    }
}
