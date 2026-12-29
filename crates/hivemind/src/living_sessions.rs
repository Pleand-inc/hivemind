use std::fmt;

use crate::own_folder::{self, OwnFolder};
use crate::record::{self, AllRecords, Record};
use crate::watcher;

#[derive(Debug)]
pub enum Failure {
    Record(record::Failure),
    WatcherNotKnown(own_folder::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Record(cause) => cause.fmt(formatter),
            Self::WatcherNotKnown(cause) => {
                write!(
                    formatter,
                    "Whether a session is watched is not known. {cause}"
                )
            }
        }
    }
}

pub struct LivingSessions {
    pub lines: String,
    pub unread: Vec<Failure>,
}

fn line_of(own: &OwnFolder, record: &Record) -> Result<Option<String>, Failure> {
    let Some(session) = record
        .session
        .as_ref()
        .filter(|session| session.process.is_there())
    else {
        return Ok(None);
    };
    let work = if record.steps.hold_an_end_of_the_work() {
        "ended"
    } else {
        "working"
    };
    let watcher = if watcher::is_there(own, &record.id).map_err(Failure::WatcherNotKnown)? {
        "watched"
    } else {
        "unwatched"
    };
    Ok(Some(format!(
        "{}\t{}\t{work}\t{watcher}\n",
        record.id.text(),
        session.process.number
    )))
}

pub fn on_this_computer(own: &OwnFolder) -> Result<LivingSessions, Failure> {
    let AllRecords { read, unread } = record::all(own).map_err(Failure::Record)?;
    let mut living = LivingSessions {
        lines: String::new(),
        unread: unread.into_iter().map(Failure::Record).collect(),
    };
    for record in &read {
        match line_of(own, record) {
            Ok(line) => living.lines.extend(line),
            Err(cause) => living.unread.push(cause),
        }
    }
    Ok(living)
}
