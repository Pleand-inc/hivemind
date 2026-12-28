use std::ffi::OsStr;
use std::fmt;
use std::time::Duration;

use nix::errno::Errno;

use crate::identifier::Identifier;
use crate::moment::Moment;
use crate::own_folder::{self, OwnFolder};
use crate::record;
use crate::start_of_a_watcher::{self, detach, lock};
use crate::watch::{Act, Clock, TIME_BETWEEN_LOOKS, Watch};
use crate::watched_work::WatchedWork;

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

pub fn watch(
    own: OwnFolder,
    word: &OsStr,
    clock: &Clock<impl Fn() -> Moment, impl Fn(Duration)>,
) -> Result<(), Failure> {
    detach().map_err(Failure::NotDetached)?;
    let record = record::called(&own, word).map_err(Failure::Record)?;
    let Some(session) = record.session else {
        return Err(Failure::NoSession(record.id));
    };
    let _held_until_the_end = lock(&own, record.id.text())
        .map_err(Failure::NotLocked)?
        .ok_or_else(|| Failure::WatchedAlready(record.id.clone()))?;
    let mut watch = Watch::begun_at((clock.now)(), session.process.clone());
    let mut watched = WatchedWork::with_the_session(session, record.id, own);
    loop {
        watched.remember_the_program_of_the_list();
        watch.look(|| watched.process_that_replaced_the_last());
        watched.write_the_session_down();
        match watch.act_at((clock.now)(), || watched.has_to_tell()) {
            Act::Wait => {}
            Act::SendAHeartbeat => watched.send_a_heartbeat(),
            Act::TellTheEnd => watched.tell_the_end(),
            Act::End => return Ok(()),
        }
        (clock.pause)(TIME_BETWEEN_LOOKS);
    }
}
