use std::ffi::{OsStr, OsString};
use std::fmt;

use crate::identifier::Identifier;
use crate::own_folder::OwnFolder;
use crate::record::{self, Record};
use crate::requests::End;

const SESSION: &str = "CLAUDE_CODE_SESSION_ID";

#[derive(Debug)]
pub enum Failure {
    NoSession,
    RecordsNotListed(record::Failure),
    SessionOfTwoWorks(Identifier, Identifier),
}

#[derive(Clone, Debug)]
pub struct WorkOfTheSession {
    pub id: Identifier,
    pub end: Option<End>,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub of_claude_code: Identifier,
    pub work: Option<WorkOfTheSession>,
}

impl Session {
    #[must_use]
    pub fn at_the_server(&self) -> &Identifier {
        self.work
            .as_ref()
            .map_or(&self.of_claude_code, |work| &work.id)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSession => write!(
                formatter,
                "{SESSION} holds no id of a session of Claude Code."
            ),
            Self::RecordsNotListed(cause) => write!(
                formatter,
                "Whether hivemind started this session for a work is not known. {cause}"
            ),
            Self::SessionOfTwoWorks(one, other) => write!(
                formatter,
                "The records of two works, {} and {}, name the session that {SESSION} gives, so it is not known for which it acts.",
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

#[must_use]
pub fn is_of_the_session(record: &Record, session: &Identifier) -> bool {
    record
        .session
        .as_ref()
        .is_some_and(|started| [session.text(), first_part_of(session)].contains(&&*started.id))
}

pub fn session_of_claude_code(
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<Identifier, Failure> {
    variable(SESSION)
        .as_deref()
        .and_then(OsStr::to_str)
        .and_then(Identifier::of)
        .ok_or(Failure::NoSession)
}

pub fn session_that_runs_it(
    own: &OwnFolder,
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<Session, Failure> {
    let of_claude_code = session_of_claude_code(variable)?;
    let mut works = record::all(own)
        .map_err(Failure::RecordsNotListed)?
        .read
        .into_iter()
        .filter(|record| is_of_the_session(record, &of_claude_code))
        .map(|record| WorkOfTheSession {
            end: record.steps.end(),
            id: record.id,
        });
    let work = match (works.next(), works.next()) {
        (Some(one), Some(other)) => return Err(Failure::SessionOfTwoWorks(one.id, other.id)),
        (work, _) => work,
    };
    Ok(Session {
        of_claude_code,
        work,
    })
}
