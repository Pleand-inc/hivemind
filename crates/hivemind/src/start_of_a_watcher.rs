use std::env;
use std::fmt;
use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::unistd::setsid;

use crate::own_folder::{self, OwnFolder};

const FOLDER_OF_THE_LOCKS: &str = "sessions";
const FOLDER: &str = "/";
const LONGEST_START: Duration = Duration::from_secs(2);
const LONGEST_WAIT_FOR_THE_LOCK: Duration = Duration::from_secs(1);
const PAUSE_BETWEEN_LOOKS: Duration = Duration::from_millis(20);

#[derive(Debug)]
pub enum Failure {
    OwnPathNotKnown(io::Error),
    NotStarted(PathBuf, io::Error),
    Ended(ExitStatus),
    EndNotKnown(io::Error),
    LockNotRead(own_folder::Failure),
    DidNotTakeTheLock,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OwnPathNotKnown(cause) => write!(
                formatter,
                "The path of hivemind itself could not be read: {cause}"
            ),
            Self::NotStarted(hivemind, cause) => {
                write!(
                    formatter,
                    "{} could not be started: {cause}",
                    hivemind.display()
                )
            }
            Self::Ended(status) => write!(formatter, "The watcher ended at once with {status}."),
            Self::EndNotKnown(cause) => write!(
                formatter,
                "Whether the watcher runs could not be read: {cause}"
            ),
            Self::LockNotRead(cause) => cause.fmt(formatter),
            Self::DidNotTakeTheLock => write!(
                formatter,
                "The watcher did not begin within {} seconds and was ended.",
                LONGEST_START.as_secs()
            ),
        }
    }
}

fn file_of_the_lock(name: &str) -> String {
    format!("{name}.lock")
}

pub fn lock(own: &OwnFolder, name: &str) -> Result<Option<File>, own_folder::Failure> {
    own.folder(FOLDER_OF_THE_LOCKS)
        .lock_within(LONGEST_WAIT_FOR_THE_LOCK, &file_of_the_lock(name))
}

pub fn holds_the_lock(own: &OwnFolder, name: &str) -> Result<bool, own_folder::Failure> {
    own.folder(FOLDER_OF_THE_LOCKS)
        .holds_a_lock(&file_of_the_lock(name))
}

pub fn detach() -> Result<(), Errno> {
    match setsid() {
        Ok(_) | Err(Errno::EPERM) => Ok(()),
        Err(cause) => Err(cause),
    }
}

fn wait_until_it_holds_the_lock(
    watcher: &mut Child,
    own: &OwnFolder,
    name: &str,
) -> Result<(), Failure> {
    let start = Instant::now();
    loop {
        let is_late = start.elapsed() >= LONGEST_START;
        if let Some(status) = watcher.try_wait().map_err(Failure::EndNotKnown)? {
            return Err(Failure::Ended(status));
        }
        if holds_the_lock(own, name).map_err(Failure::LockNotRead)? {
            return Ok(());
        }
        if is_late {
            return Err(Failure::DidNotTakeTheLock);
        }
        thread::sleep(PAUSE_BETWEEN_LOOKS);
    }
}

pub fn start(own: &OwnFolder, name: &str, words: &[&str]) -> Result<(), Failure> {
    own.folder(FOLDER_OF_THE_LOCKS)
        .make_the_file_of_a_lock(&file_of_the_lock(name))
        .map_err(Failure::LockNotRead)?;
    if holds_the_lock(own, name).map_err(Failure::LockNotRead)? {
        return Ok(());
    }
    let hivemind = env::current_exe().map_err(Failure::OwnPathNotKnown)?;
    let mut watcher = Command::new(&hivemind)
        .args(words)
        .current_dir(FOLDER)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|cause| Failure::NotStarted(hivemind, cause))?;
    wait_until_it_holds_the_lock(&mut watcher, own, name).or_else(|cause| {
        watcher
            .kill()
            .and_then(|()| watcher.wait())
            .map_err(Failure::EndNotKnown)?;
        Err(cause)
    })
}
