use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io;
use std::os::fd::RawFd;

use nix::errno::Errno;
use nix::unistd::close;

const LISTED_IN: &str = "/dev/fd";
const LAST_STANDARD_FILE: RawFd = 2;

#[derive(Debug)]
pub enum Failure {
    NotListed(io::Error),
    NotClosed(RawFd, Errno),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotListed(cause) => write!(
                formatter,
                "The open files that hivemind was started with could not be read in {LISTED_IN}: {cause}"
            ),
            Self::NotClosed(number, cause) => write!(
                formatter,
                "The open file {number} that hivemind was started with could not be closed: {cause}"
            ),
        }
    }
}

fn names_listed() -> io::Result<Vec<OsString>> {
    fs::read_dir(LISTED_IN)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect()
}

fn close_when_open(number: RawFd) -> Result<(), Failure> {
    match close(number) {
        Ok(()) | Err(Errno::EBADF) => Ok(()),
        Err(cause) => Err(Failure::NotClosed(number, cause)),
    }
}

pub fn close_all_but_the_standard_ones() -> Result<(), Failure> {
    names_listed()
        .map_err(Failure::NotListed)?
        .iter()
        .filter_map(|name| name.to_str()?.parse().ok())
        .filter(|number| *number > LAST_STANDARD_FILE)
        .try_for_each(close_when_open)
}
