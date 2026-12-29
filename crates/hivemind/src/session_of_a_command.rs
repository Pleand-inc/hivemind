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

#[derive(Debug)]
pub struct Session {
    pub of_claude_code: Identifier,
    pub at_the_server: Identifier,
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
) -> Result<Session, Failure> {
    let of_claude_code = variable(SESSION)
        .as_deref()
        .and_then(OsStr::to_str)
        .and_then(Identifier::of)
        .ok_or(Failure::NoSession)?;
    let mut works = record::all(own)
        .map_err(Failure::RecordsNotListed)?
        .read
        .into_iter()
        .filter(|record| is_of_the_session(record, &of_claude_code))
        .map(|record| record.id);
    let at_the_server = match (works.next(), works.next()) {
        (Some(one), Some(other)) => return Err(Failure::SessionOfTwoWorks(one, other)),
        (Some(work), None) => work,
        (None, _) => of_claude_code.clone(),
    };
    Ok(Session {
        of_claude_code,
        at_the_server,
    })
}
