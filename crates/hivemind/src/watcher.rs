use std::ffi::OsStr;
use std::fmt;
use std::path::Path;
use std::time::Duration;

use nix::errno::Errno;

use crate::detached::{self, Detached, detach};
use crate::ends_of_questions::EndsOfQuestions;
use crate::identifier::Identifier;
use crate::moment::Moment;
use crate::own_folder::{self, OwnFolder};
use crate::record;
use crate::time_of_a_session::TriesToEndASession;
use crate::watch::{Act, Clock, TIME_BETWEEN_LOOKS, Watch};
use crate::watched_work::WatchedWork;

const FOLDER_OF_THE_LOCKS: &str = "sessions";
const TIME_BETWEEN_TWO_TRIES: Duration = Duration::from_secs(1);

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

fn watcher_of(own: &OwnFolder, id: &Identifier) -> Detached {
    Detached::known_by_its_lock(own.folder(FOLDER_OF_THE_LOCKS), id.text())
}

pub fn is_there(own: &OwnFolder, id: &Identifier) -> Result<bool, own_folder::Failure> {
    watcher_of(own, id).holds_its_lock()
}

pub fn start(own: &OwnFolder, id: &Identifier, hivemind: &Path) -> Result<(), detached::Failure> {
    watcher_of(own, id).start(hivemind, &["session", "watch", id.text()])
}

fn tell_until_the_next_look(
    ends: &mut EndsOfQuestions,
    watched: &mut WatchedWork,
    clock: &Clock<impl Fn() -> Moment, impl Fn(Duration)>,
) {
    let last_look = (clock.now)();
    while (clock.now)().gone_since(&last_look).on_the_steady_clock < TIME_BETWEEN_LOOKS {
        ends.tell_until_one_is_not_taken();
        watched.tell_what_it_passed_over();
        (clock.pause)(TIME_BETWEEN_TWO_TRIES);
    }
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
    let _held_until_the_end = watcher_of(&own, &record.id)
        .lock()
        .map_err(Failure::NotLocked)?
        .ok_or_else(|| Failure::WatchedAlready(record.id.clone()))?;
    let mut watch = Watch::begun_at((clock.now)(), session.process.clone());
    let mut tries = TriesToEndASession::from_the_millisecond(record.ends_at);
    let mut ends = EndsOfQuestions::in_the_work(record.id.clone(), own.clone());
    let mut watched = WatchedWork::with_the_session(session, record.id, own);
    loop {
        watched.remember_the_programs_of_the_agent();
        watch.look(|| watched.process_that_replaced_the_last());
        watched.write_the_session_down();
        if watch.found_the_process() && tries.begin_one_at((clock.now)()) {
            watched.end_the_session();
        }
        match watch.act_at((clock.now)(), || ends.wait() || watched.has_to_tell()) {
            Act::Wait => {}
            Act::SendAHeartbeat => {
                ends.try_again();
                watched.send_a_heartbeat();
            }
            Act::TellTheEnd => {
                ends.try_again();
                watched.tell_the_end();
            }
            Act::End => {
                ends.remove_the_questions();
                return Ok(());
            }
        }
        tell_until_the_next_look(&mut ends, &mut watched, clock);
    }
}
