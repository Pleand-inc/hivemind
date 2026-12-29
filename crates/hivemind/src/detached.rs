use std::fmt;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::sys::wait::{WaitPidFlag, WaitStatus, waitpid};
use nix::unistd::setsid;

use crate::own_folder::{self, LockThatWasMade, OwnFolder};

const FOLDER: &str = "/";
const END_OF_THE_NAME_OF_A_LOCK: &str = ".lock";
const LONGEST_START: Duration = Duration::from_secs(2);
const LONGEST_WAIT_FOR_THE_LOCK: Duration = Duration::from_secs(1);
const PAUSE_BETWEEN_LOOKS: Duration = Duration::from_millis(20);

#[derive(Debug)]
pub enum Failure {
    NotStarted(PathBuf, io::Error),
    Ended(ExitStatus),
    EndNotKnown(io::Error),
    LockNotRead(own_folder::Failure),
    DidNotTakeTheLock,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotStarted(hivemind, cause) => {
                write!(
                    formatter,
                    "{} could not be started: {cause}",
                    hivemind.display()
                )
            }
            Self::Ended(status) => write!(
                formatter,
                "The process that hivemind started for it ended at once with {status}."
            ),
            Self::EndNotKnown(cause) => write!(
                formatter,
                "Whether the process that hivemind started for it runs could not be read: {cause}"
            ),
            Self::LockNotRead(cause) => cause.fmt(formatter),
            Self::DidNotTakeTheLock => write!(
                formatter,
                "The process that hivemind started for it did not begin within {} seconds and was ended.",
                LONGEST_START.as_secs()
            ),
        }
    }
}

pub struct Detached {
    locks: OwnFolder,
    lock: String,
}

pub fn detach() -> Result<(), Errno> {
    match setsid() {
        Ok(_) | Err(Errno::EPERM) => Ok(()),
        Err(cause) => Err(cause),
    }
}

pub fn collect_those_that_ended() {
    while waitpid(None, Some(WaitPidFlag::WNOHANG))
        .is_ok_and(|status| status != WaitStatus::StillAlive)
    {}
}

impl Detached {
    #[must_use]
    pub fn known_by_its_lock(locks: OwnFolder, name: &str) -> Self {
        Self {
            locks,
            lock: format!("{name}{END_OF_THE_NAME_OF_A_LOCK}"),
        }
    }

    pub fn all_with_a_lock_in(locks: &OwnFolder) -> Result<Vec<Self>, own_folder::Failure> {
        Ok(locks
            .names()?
            .iter()
            .filter_map(|name| name.to_str()?.strip_suffix(END_OF_THE_NAME_OF_A_LOCK))
            .map(|name| Self::known_by_its_lock(locks.clone(), name))
            .collect())
    }

    pub fn lock(&self) -> Result<Option<File>, own_folder::Failure> {
        self.locks
            .lock_within(LONGEST_WAIT_FOR_THE_LOCK, &self.lock)
    }

    pub fn lock_that_was_made(&self) -> Result<LockThatWasMade, own_folder::Failure> {
        self.locks
            .lock_that_was_made(LONGEST_WAIT_FOR_THE_LOCK, &self.lock)
    }

    pub fn holds_its_lock(&self) -> Result<bool, own_folder::Failure> {
        self.locks.holds_a_lock(&self.lock)
    }

    pub fn remove_the_file_of_its_lock(&self) -> Result<(), own_folder::Failure> {
        self.locks.remove(&self.lock)
    }

    fn wait_until_it_holds_its_lock(&self, started: &mut Child) -> Result<(), Failure> {
        let start = Instant::now();
        loop {
            let is_late = start.elapsed() >= LONGEST_START;
            let end = started.try_wait().map_err(Failure::EndNotKnown)?;
            if self.holds_its_lock().map_err(Failure::LockNotRead)? {
                return Ok(());
            }
            if let Some(status) = end {
                return Err(Failure::Ended(status));
            }
            if is_late {
                return Err(Failure::DidNotTakeTheLock);
            }
            thread::sleep(PAUSE_BETWEEN_LOOKS);
        }
    }

    pub fn start(&self, hivemind: &Path, words: &[&str]) -> Result<(), Failure> {
        self.locks
            .make_the_file_of_a_lock(&self.lock)
            .map_err(Failure::LockNotRead)?;
        if self.holds_its_lock().map_err(Failure::LockNotRead)? {
            return Ok(());
        }
        let mut started = Command::new(hivemind)
            .args(words)
            .current_dir(FOLDER)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|cause| Failure::NotStarted(hivemind.to_owned(), cause))?;
        self.wait_until_it_holds_its_lock(&mut started)
            .or_else(|cause| {
                started
                    .kill()
                    .and_then(|()| started.wait())
                    .map_err(Failure::EndNotKnown)?;
                Err(cause)
            })
    }
}
