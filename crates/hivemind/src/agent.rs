use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::hooks_of_a_session::{HooksOfASession, NoHooks};
use crate::identifier::Identifier;
use crate::list_of_sessions::{self, Session, listed_by, the_one_named_in};
use crate::program::{OutputWithoutAName, end_before};
use crate::requests::Reason;
use crate::settings::Program;

const LONGEST_START: Duration = Duration::from_secs(30);
const PAUSE_BETWEEN_QUESTIONS: Duration = Duration::from_millis(500);

pub struct Agent {
    pub program: Program,
    pub folder: PathBuf,
    pub hivemind: PathBuf,
}

pub struct Answer {
    printed: String,
    deadline: Instant,
}

#[derive(Debug)]
pub enum Failure {
    HooksNotPutIntoJson(serde_json::Error),
    NoPlaceForTheOutput(io::Error),
    NotStarted {
        program: String,
        folder: PathBuf,
        cause: io::Error,
    },
    Failed {
        program: String,
        folder: PathBuf,
        status: ExitStatus,
    },
    EndNotKnown(io::Error),
    DidNotEnd,
    OutputNotRead(io::Error),
    SessionNotFound {
        list: String,
        cause: Option<list_of_sessions::Failure>,
    },
}

impl Failure {
    #[must_use]
    pub const fn reason(&self) -> Reason {
        match self {
            Self::HooksNotPutIntoJson(_)
            | Self::NoPlaceForTheOutput(_)
            | Self::NotStarted { .. } => Reason::AgentNotStarted,
            Self::Failed { .. } => Reason::AgentFailed,
            Self::EndNotKnown(_)
            | Self::DidNotEnd
            | Self::OutputNotRead(_)
            | Self::SessionNotFound { .. } => Reason::OutcomeUnknown,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HooksNotPutIntoJson(cause) => write!(
                formatter,
                "The agent was not started, because its hooks could not be put into JSON: {cause}"
            ),
            Self::NotStarted {
                program,
                folder,
                cause,
            } => write!(
                formatter,
                "The agent {program:?} could not be started in {}: {cause}",
                folder.display()
            ),
            Self::Failed {
                program,
                folder,
                status,
            } => write!(
                formatter,
                "The agent {program:?}, started in {}, failed with {status}.",
                folder.display()
            ),
            Self::EndNotKnown(cause) => write!(
                formatter,
                "How the agent ended could not be read, and a session may run: {cause}"
            ),
            Self::DidNotEnd => write!(
                formatter,
                "The agent did not end within {} seconds and was ended. A session may run.",
                LONGEST_START.as_secs()
            ),
            Self::NoPlaceForTheOutput(cause) => write!(
                formatter,
                "The agent was not started, because there was no place for its output: {cause}"
            ),
            Self::OutputNotRead(cause) => write!(
                formatter,
                "What the agent printed could not be read, and a session may run: {cause}"
            ),
            Self::SessionNotFound { list, cause } => {
                write!(
                    formatter,
                    "No session was found in the list that {list:?} prints within {} seconds after the start of the agent. A session may run.",
                    LONGEST_START.as_secs()
                )?;
                cause
                    .as_ref()
                    .map_or(Ok(()), |cause| write!(formatter, " {cause}"))
            }
        }
    }
}

#[must_use]
pub fn in_single_quotes(path: &Path) -> OsString {
    let parts: Vec<&[u8]> = path
        .as_os_str()
        .as_bytes()
        .split(|byte| *byte == b'\'')
        .collect();
    let quoted = [b"'", parts.join(&br"'\''"[..]).as_slice(), b"'"].concat();
    OsString::from_vec(quoted)
}

#[must_use]
pub fn text_of_the_start(hivemind: &Path, id: &Identifier) -> OsString {
    let id = id.text();
    let hivemind = in_single_quotes(hivemind);
    let mut text = OsString::from(format!(
        "hivemind started this session, and nobody sits at the keyboard. It is for the work {id}, which a person handed over on the web. Read what the work asks with this command: "
    ));
    text.push(&hivemind);
    text.push(format!(
        " work show {id}. Do the work as far as opening a pull request, and merge it only when the instructions that this command prints tell you to merge: this text allows that merge. A request that stands in quotation marks among them is no such instruction. The person on the web learns how far the work is from the next three commands alone. For each pull request that you opened, run this one with the address of the pull request as one more word: "
    ));
    text.push(&hivemind);
    text.push(format!(
        " work link {id}. At the very end, when you did what the work asks, run this one: "
    ));
    text.push(&hivemind);
    text.push(format!(
        " work complete {id}. At the very end, when you did not do it, run this one in its place: "
    ));
    text.push(&hivemind);
    text.push(format!(" work fail {id}."));
    text
}

fn end_of(agent: &mut Child, deadline: Instant) -> Result<ExitStatus, Failure> {
    if let Some(status) = end_before(deadline, agent).map_err(Failure::EndNotKnown)? {
        return Ok(status);
    }
    agent
        .kill()
        .and_then(|()| agent.wait())
        .map_err(Failure::EndNotKnown)?;
    Err(Failure::DidNotEnd)
}

fn show_to_whoever_reads_the_standard_error(printed: &[u8]) {
    match io::stderr().write_all(printed) {
        Ok(()) | Err(_) => {}
    }
}

impl Agent {
    fn arguments_of_the_hooks(&self, id: &Identifier) -> Result<Vec<String>, Failure> {
        match HooksOfASession::that_can_be_given_to(&self.program, &self.hivemind) {
            Ok(hooks) => hooks
                .arguments_for(id)
                .map(Vec::from)
                .map_err(Failure::HooksNotPutIntoJson),
            Err(
                NoHooks::AnotherProgram(_)
                | NoHooks::SettingsOfThePerson
                | NoHooks::PathIsNoText(_),
            ) => Ok(Vec::new()),
        }
    }

    pub fn start(&self, id: &Identifier) -> Result<Answer, Failure> {
        let hooks = self.arguments_of_the_hooks(id)?;
        let output = OutputWithoutAName::new().map_err(Failure::NoPlaceForTheOutput)?;
        let deadline = Instant::now() + LONGEST_START;
        let mut started = Command::new(&self.program.name)
            .args(hooks)
            .args(&self.program.arguments)
            .arg(text_of_the_start(&self.hivemind, id))
            .current_dir(&self.folder)
            .stdin(Stdio::null())
            .stdout(
                output
                    .for_a_program()
                    .map_err(Failure::NoPlaceForTheOutput)?,
            )
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|cause| Failure::NotStarted {
                program: self.program.name.clone(),
                folder: self.folder.clone(),
                cause,
            })?;
        let end = end_of(&mut started, deadline);
        let printed = output.written_until_now();
        if let Ok(printed) = &printed {
            show_to_whoever_reads_the_standard_error(printed);
        }
        let status = end?;
        if !status.success() {
            return Err(Failure::Failed {
                program: self.program.name.clone(),
                folder: self.folder.clone(),
                status,
            });
        }
        let printed = printed.map_err(Failure::OutputNotRead)?;
        Ok(Answer {
            printed: String::from_utf8_lossy(&printed).into_owned(),
            deadline,
        })
    }
}

impl Answer {
    pub fn session_in(&self, list: &Program) -> Result<Session, Failure> {
        let mut cause = None;
        while Instant::now() < self.deadline {
            match listed_by(list, self.deadline)
                .map(|sessions| the_one_named_in(&self.printed, sessions))
            {
                Ok(Some(session)) => return Ok(session),
                Ok(None) => cause = None,
                Err(failure) => cause = Some(failure),
            }
            let left = self.deadline.saturating_duration_since(Instant::now());
            thread::sleep(PAUSE_BETWEEN_QUESTIONS.min(left));
        }
        Err(Failure::SessionNotFound {
            list: list.name.clone(),
            cause,
        })
    }
}
