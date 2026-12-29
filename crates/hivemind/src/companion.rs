use std::fmt;
use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::Duration;

use nix::errno::Errno;

use crate::detached::{self, Detached, collect_those_that_ended, detach};
use crate::moment::Moment;
use crate::own_folder::{self, OwnFolder};
use crate::process::Process;
use crate::round::{Look, Rounds};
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
    companion_of(process, own).start(
        hivemind,
        &["session", "accompany", &process.number.to_string()],
    )
}

fn was_removed(file: &File) -> bool {
    file.metadata().is_ok_and(|found| found.nlink() == 0)
}

pub fn accompany(
    rounds: &Rounds,
    clock: &Clock<impl Fn() -> Moment, impl Fn(Duration)>,
) -> Result<(), Failure> {
    detach().map_err(Failure::NotDetached)?;
    let companion = companion_of(&rounds.process, &rounds.own);
    let held_until_the_end = companion
        .lock()
        .map_err(Failure::NotLocked)?
        .ok_or(Failure::AccompaniedAlready(rounds.process.number))?;
    while rounds.process.is_there() && !was_removed(&held_until_the_end) {
        collect_those_that_ended();
        match rounds.look(&clock.now) {
            Look::GoesOn => (clock.pause)(TIME_BETWEEN_LOOKS),
            Look::IsOfTheSessionOfAWork | Look::SessionEnded => break,
        }
    }
    if was_removed(&held_until_the_end) {
        Ok(())
    } else {
        companion
            .remove_the_file_of_its_lock()
            .map_err(Failure::LockNotRemoved)
    }
}
