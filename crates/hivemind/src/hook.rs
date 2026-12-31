use std::ffi::{OsStr, OsString};
use std::fmt;
use std::os::unix::ffi::OsStrExt;

use crate::process::Process;

const PROCESS: &str = "CLAUDE_PID";
const ATTENDED: &str = "CLAUDE_CODE_SESSION_ATTENDED";
const REMOTE: &str = "CLAUDE_CODE_REMOTE";
const OPTION_OF_A_BRIDGE: &[u8] = b"--sdk-url";

#[derive(Debug)]
pub enum Failure {
    NoProcess(Option<OsString>),
    ArgumentsNotRead(u32),
    NeitherAttendedNorNot(Option<OsString>),
}

pub enum Opened {
    ByAPerson(Process),
    ByNoPerson,
    InTheCloud,
}

fn what_holds_of(variable: &str, value: Option<&OsString>) -> String {
    value.map_or_else(
        || format!("{variable} is not set"),
        |value| format!("{variable} is {:?}", value.to_string_lossy()),
    )
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProcess(value) => write!(
                formatter,
                "{}, and names no process that is there.",
                what_holds_of(PROCESS, value.as_ref())
            ),
            Self::ArgumentsNotRead(number) => write!(
                formatter,
                "The arguments of the process {number}, which {PROCESS} names, could not be read."
            ),
            Self::NeitherAttendedNorNot(value) => write!(
                formatter,
                "{}, and hivemind knows 0 and 1.",
                what_holds_of(ATTENDED, value.as_ref())
            ),
        }
    }
}

fn is_the_option_of_a_bridge(argument: &OsString) -> bool {
    argument
        .as_bytes()
        .strip_prefix(OPTION_OF_A_BRIDGE)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(b"="))
}

pub fn is_reached_through_a_bridge(process: &Process) -> Result<bool, Failure> {
    process
        .arguments()
        .map(|arguments| arguments.iter().any(is_the_option_of_a_bridge))
        .ok_or(Failure::ArgumentsNotRead(process.number))
}

fn process_named_by(value: Option<OsString>) -> Result<Process, Failure> {
    value
        .as_deref()
        .and_then(OsStr::to_str)
        .and_then(|number| number.parse().map_or(None, Process::with_the_number))
        .ok_or(Failure::NoProcess(value))
}

pub fn process_of_the_session(
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<Process, Failure> {
    process_named_by(variable(PROCESS))
}

pub fn how_the_session_was_opened(
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<Opened, Failure> {
    if variable(REMOTE).is_some_and(|value| value == "true") {
        return Ok(Opened::InTheCloud);
    }
    let attended = variable(ATTENDED);
    let is_attended = match attended.as_deref().map(OsStr::as_bytes) {
        Some(b"1") => true,
        Some(b"0") => false,
        Some(_) | None => return Err(Failure::NeitherAttendedNorNot(attended)),
    };
    let process = process_of_the_session(variable)?;
    if is_attended || is_reached_through_a_bridge(&process)? {
        Ok(Opened::ByAPerson(process))
    } else {
        Ok(Opened::ByNoPerson)
    }
}

pub fn is_known_to_be_opened_by_a_person(variable: impl Fn(&str) -> Option<OsString>) -> bool {
    match how_the_session_was_opened(variable) {
        Ok(Opened::ByAPerson(_)) => true,
        Ok(Opened::ByNoPerson | Opened::InTheCloud) | Err(_) => false,
    }
}
