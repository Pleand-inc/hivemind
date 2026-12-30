use std::env;
use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{self, Path, PathBuf};

const RIGHTS_TO_RUN: u32 = 0o111;

#[derive(Debug)]
pub enum Failure {
    NotRead(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(cause) => write!(
                formatter,
                "The path of hivemind itself could not be read: {cause}"
            ),
        }
    }
}

fn is_a_program(file: &Path) -> bool {
    fs::metadata(file)
        .is_ok_and(|found| found.is_file() && found.permissions().mode() & RIGHTS_TO_RUN != 0)
}

fn places_that_a_shell_finds_for(word: &OsStr) -> Vec<PathBuf> {
    if word.as_bytes().contains(&b'/') {
        vec![word.into()]
    } else {
        env::var_os("PATH")
            .iter()
            .flat_map(|folders| {
                env::split_paths(folders)
                    .map(|folder| folder.join(word))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

pub fn as_it_was_called() -> Result<PathBuf, Failure> {
    env::args_os()
        .next()
        .iter()
        .flat_map(|word| places_that_a_shell_finds_for(word))
        .find(|place| is_a_program(place))
        .map_or_else(env::current_exe, path::absolute)
        .map_err(Failure::NotRead)
}
