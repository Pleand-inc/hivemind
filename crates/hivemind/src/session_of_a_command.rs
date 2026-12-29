use std::ffi::{OsStr, OsString};
use std::fmt;

use crate::identifier::Identifier;
use crate::own_folder::OwnFolder;
use crate::record::{self, Record};

const SESSION: &str = "CLAUDE_CODE_SESSION_ID";

#[derive(Debug)]
pub enum Failure {
    NoSession,
    RecordsNotListed(record::Failure),
    SessionOfTwoWorks(Identifier, Identifier),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSession => write!(
                formatter,
                "This command runs in no session of Claude Code: {SESSION} holds no id of one."
            ),
            Self::RecordsNotListed(cause) => write!(
                formatter,
                "Whether hivemind started this session for a work is not known. {cause}"
            ),
            Self::SessionOfTwoWorks(one, other) => write!(
                formatter,
                "The records of two works name this session, {} and {}, so it is not known for which it acts.",
                one.text(),
                other.text()
            ),
        }
    }
}

fn first_part_of(session: &Identifier) -> &str {
    session
        .text()
        .split_once('-')
        .map_or_else(|| session.text(), |(first, _)| first)
}

fn is_of_the_session(record: &Record, session: &Identifier) -> bool {
    record
        .session
        .as_ref()
        .is_some_and(|started| [session.text(), first_part_of(session)].contains(&&*started.id))
}

pub fn session_that_runs_it(
    own: &OwnFolder,
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<Identifier, Failure> {
    let session = variable(SESSION)
        .as_deref()
        .and_then(OsStr::to_str)
        .and_then(Identifier::of)
        .ok_or(Failure::NoSession)?;
    let mut works = record::all(own)
        .map_err(Failure::RecordsNotListed)?
        .read
        .into_iter()
        .filter(|record| is_of_the_session(record, &session))
        .map(|record| record.id);
    match (works.next(), works.next()) {
        (Some(one), Some(other)) => Err(Failure::SessionOfTwoWorks(one, other)),
        (Some(work), None) => Ok(work),
        (None, _) => Ok(session),
    }
}
