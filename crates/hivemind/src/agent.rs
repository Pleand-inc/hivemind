use std::env;
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::identifier::Identifier;
use crate::requests::Reason;
use crate::settings::Agent;

const LONGEST_START: Duration = Duration::from_secs(30);
const PAUSE_BETWEEN_LOOKS: Duration = Duration::from_millis(20);

#[derive(Debug)]
pub enum Failure {
    OwnPathNotKnown(io::Error),
    NotStarted {
        program: String,
        folder: PathBuf,
        cause: io::Error,
    },
    Failed(ExitStatus),
    EndNotKnown(io::Error),
    DidNotEnd,
}

impl Failure {
    #[must_use]
    pub const fn reason(&self) -> Reason {
        match self {
            Self::OwnPathNotKnown(_) | Self::NotStarted { .. } => Reason::AgentNotStarted,
            Self::Failed(_) => Reason::AgentFailed,
            Self::EndNotKnown(_) | Self::DidNotEnd => Reason::OutcomeUnknown,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OwnPathNotKnown(cause) => write!(
                formatter,
                "The agent was not started, because the path of hivemind itself could not be read: {cause}"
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
            Self::Failed(status) => write!(formatter, "The agent failed with {status}."),
            Self::EndNotKnown(cause) => write!(
                formatter,
                "How the agent ended could not be read, and a session may run: {cause}"
            ),
            Self::DidNotEnd => write!(
                formatter,
                "The agent did not end within {} seconds and was ended. A session may run.",
                LONGEST_START.as_secs()
            ),
        }
    }
}

fn in_single_quotes(path: &Path) -> OsString {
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
        " work show {id}. Do the work as far as opening a pull request, and do not merge it. The person on the web learns how far the work is from the next three commands alone. For each pull request that you opened, run this one with the address of the pull request as one more word: "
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

fn end_of(agent: &mut Child) -> Result<ExitStatus, Failure> {
    let start = Instant::now();
    loop {
        let is_late = start.elapsed() >= LONGEST_START;
        if let Some(status) = agent.try_wait().map_err(Failure::EndNotKnown)? {
            return Ok(status);
        }
        if is_late {
            agent
                .kill()
                .and_then(|()| agent.wait())
                .map_err(Failure::EndNotKnown)?;
            return Err(Failure::DidNotEnd);
        }
        thread::sleep(PAUSE_BETWEEN_LOOKS);
    }
}

pub fn start(agent: &Agent, folder: &Path, id: &Identifier) -> Result<(), Failure> {
    let hivemind = env::current_exe().map_err(Failure::OwnPathNotKnown)?;
    let mut started = Command::new(&agent.program)
        .args(&agent.arguments)
        .arg(text_of_the_start(&hivemind, id))
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(io::stderr())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|cause| Failure::NotStarted {
            program: agent.program.clone(),
            folder: folder.to_owned(),
            cause,
        })?;
    let status = end_of(&mut started)?;
    if status.success() {
        Ok(())
    } else {
        Err(Failure::Failed(status))
    }
}
