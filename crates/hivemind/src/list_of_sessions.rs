use std::fmt;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::identifier::Identifier;
use crate::process::Process;
use crate::program::{OutputWithoutAName, end_before};
use crate::requests::StateOfASession;
use crate::settings::Program;

pub const LONGEST_LIST: Duration = Duration::from_secs(10);
const FOLDER: &str = "/";

#[derive(Debug)]
pub enum Failure {
    NoPlaceForTheOutput(io::Error),
    NotStarted(io::Error),
    EndNotKnown(io::Error),
    DidNotEnd,
    Failed(ExitStatus),
    OutputNotRead(io::Error),
    NoList(serde_json::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPlaceForTheOutput(cause) => write!(
                formatter,
                "There was no place for the output of the program of the list: {cause}"
            ),
            Self::NotStarted(cause) => write!(
                formatter,
                "The program of the list could not be started: {cause}"
            ),
            Self::EndNotKnown(cause) => write!(
                formatter,
                "How the program of the list ended could not be read: {cause}"
            ),
            Self::DidNotEnd => formatter.write_str(
                "The program of the list still ran at the end of its time and was ended.",
            ),
            Self::Failed(status) => {
                write!(formatter, "The program of the list failed with {status}.")
            }
            Self::OutputNotRead(cause) => {
                write!(formatter, "The list could not be read: {cause}")
            }
            Self::NoList(place) => write!(
                formatter,
                "The program of the list printed no list in JSON: see line {}, column {}.",
                place.line(),
                place.column()
            ),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Session {
    pub id: String,
    #[serde(flatten)]
    pub process: Process,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Entry {
    WithAProcess { id: String, pid: u32 },
    Another(IgnoredAny),
}

impl Entry {
    fn session(self) -> Option<Session> {
        match self {
            Self::WithAProcess { id, pid } => {
                Process::with_the_number(pid).map(|process| Session { id, process })
            }
            Self::Another(_) => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct SessionInAProcess {
    pub process: u32,
    pub session: Identifier,
    pub state: Option<StateOfASession>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Busy,
    Waiting,
    Idle,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StatusInTheList {
    Known(Status),
    Another(IgnoredAny),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum EntryOnASession {
    InAProcess {
        pid: u32,
        #[serde(rename = "sessionId")]
        session: Identifier,
        status: Option<StatusInTheList>,
    },
    Another(IgnoredAny),
}

impl StatusInTheList {
    const fn state(&self) -> Option<StateOfASession> {
        match self {
            Self::Known(Status::Busy) => Some(StateOfASession::Working),
            Self::Known(Status::Waiting) => Some(StateOfASession::Asking),
            Self::Known(Status::Idle) => Some(StateOfASession::Idle),
            Self::Another(_) => None,
        }
    }
}

impl EntryOnASession {
    fn session(self) -> Option<SessionInAProcess> {
        match self {
            Self::InAProcess {
                pid,
                session,
                status,
            } => Some(SessionInAProcess {
                process: pid,
                session,
                state: status.as_ref().and_then(StatusInTheList::state),
            }),
            Self::Another(_) => None,
        }
    }
}

fn end_with_what_it_started(program: &mut Child) -> io::Result<ExitStatus> {
    let group = i32::try_from(program.id()).map_err(io::Error::other)?;
    killpg(Pid::from_raw(group), Signal::SIGKILL)?;
    program.wait()
}

fn output_of(program: &Program, deadline: Instant) -> Result<Vec<u8>, Failure> {
    let output = OutputWithoutAName::new().map_err(Failure::NoPlaceForTheOutput)?;
    let mut started = Command::new(&program.name)
        .args(&program.arguments)
        .current_dir(FOLDER)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(
            output
                .for_a_program()
                .map_err(Failure::NoPlaceForTheOutput)?,
        )
        .stderr(Stdio::null())
        .spawn()
        .map_err(Failure::NotStarted)?;
    let Some(status) = end_before(deadline, &mut started).map_err(Failure::EndNotKnown)? else {
        end_with_what_it_started(&mut started).map_err(Failure::EndNotKnown)?;
        return Err(Failure::DidNotEnd);
    };
    if status.success() {
        output.written_until_now().map_err(Failure::OutputNotRead)
    } else {
        Err(Failure::Failed(status))
    }
}

pub fn sessions_in(list: &[u8]) -> Result<Vec<Session>, Failure> {
    let entries: Vec<Entry> = serde_json::from_slice(list).map_err(Failure::NoList)?;
    Ok(entries.into_iter().filter_map(Entry::session).collect())
}

pub fn listed_by(program: &Program, deadline: Instant) -> Result<Vec<Session>, Failure> {
    sessions_in(&output_of(program, deadline)?)
}

pub fn sessions_in_processes_listed_by(
    program: &Program,
    deadline: Instant,
) -> Result<Vec<SessionInAProcess>, Failure> {
    let entries: Vec<EntryOnASession> =
        serde_json::from_slice(&output_of(program, deadline)?).map_err(Failure::NoList)?;
    Ok(entries
        .into_iter()
        .filter_map(EntryOnASession::session)
        .collect())
}

fn is_of_a_word(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '-' | '_')
}

fn stands_as_a_word_in(text: &str, id: &str) -> bool {
    id.chars().next().is_some_and(|first| {
        text.match_indices(first).any(|(place, _)| {
            text.split_at_checked(place).is_some_and(|(before, from)| {
                !before.ends_with(is_of_a_word)
                    && from
                        .strip_prefix(id)
                        .is_some_and(|after| !after.starts_with(is_of_a_word))
            })
        })
    })
}

#[must_use]
pub fn the_one_named_in(printed: &str, sessions: Vec<Session>) -> Option<Session> {
    let mut named = sessions
        .into_iter()
        .filter(|session| stands_as_a_word_in(printed, &session.id));
    let first = named.next()?;
    named.next().is_none().then_some(first)
}
