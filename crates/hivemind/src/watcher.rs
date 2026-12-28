use std::ffi::OsStr;
use std::fmt;

use nix::errno::Errno;

use crate::identifier::Identifier;
use crate::own_folder::{self, OwnFolder};
use crate::record;
use crate::start_of_a_watcher::{self, detach, lock};
use crate::watch;

#[derive(Debug)]
pub enum Failure {
    NotDetached(Errno),
    Record(record::Failure),
    NoSession(Identifier),
    NotLocked(own_folder::Failure),
    WatchedAlready(Identifier),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotDetached(cause) => write!(
                formatter,
                "The watcher could not leave the terminal: {cause}"
            ),
            Self::Record(cause) => cause.fmt(formatter),
            Self::NoSession(id) => write!(
                formatter,
                "No session of the work {} is known on this computer.",
                id.text()
            ),
            Self::NotLocked(cause) => cause.fmt(formatter),
            Self::WatchedAlready(id) => write!(
                formatter,
                "The session of the work {} is watched already.",
                id.text()
            ),
        }
    }
}

pub fn start(own: &OwnFolder, id: &Identifier) -> Result<(), start_of_a_watcher::Failure> {
    start_of_a_watcher::start(own, id.text(), &["session", "watch", id.text()])
}

pub fn watch(own: &OwnFolder, word: &OsStr) -> Result<(), Failure> {
    detach().map_err(Failure::NotDetached)?;
    let record = record::called(own, word).map_err(Failure::Record)?;
    let Some(session) = record.session else {
        return Err(Failure::NoSession(record.id));
    };
    let _held_until_the_end = lock(own, record.id.text())
        .map_err(Failure::NotLocked)?
        .ok_or(Failure::WatchedAlready(record.id))?;
    watch::until_it_is_gone(&session.process);
    Ok(())
}
