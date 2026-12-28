use std::fmt;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::Instant;

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::process::Process;
use crate::program::{OutputWithoutAName, end_before};
use crate::settings::Program;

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
