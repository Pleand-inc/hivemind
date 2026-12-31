use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Serialize;

use crate::branches_of_the_remote::{address_of_the_remote_of, commits_at_the_remote_of};
use crate::checked_repository::is_a_name;
use crate::ending_signals::{EndingSignal, EndingSignals};
use crate::files_as_a_commit::{Between, line_of, text_of};
use crate::git::{branch_of_the_part, git_in};
use crate::program_until_a_signal;

pub const MOST_BYTES_OF_A_BUNDLE: u64 = 3_000_000;
const MOST_PARTS: usize = 20;
const THE_CHECKOUT: &str = ".";

#[derive(Debug)]
pub enum Failure {
    NotRun(io::Error),
    NotOverWithin(Duration),
    Signal(EndingSignal),
    NoRepository,
    NoCommit,
    NoRemote,
    NameOfAnotherForm,
    NoCommitMade(PathBuf),
    BranchesNotTold(PathBuf),
    PathOfAnotherForm(PathBuf),
    TooManyParts,
    NoBundle,
    TooLarge(u64),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SentPart {
    pub path: String,
    pub commit: String,
}

#[derive(Debug, Serialize)]
pub struct SentCode {
    pub repository: String,
    pub parts: Vec<SentPart>,
    pub bundle: Option<String>,
}

struct Gathered {
    parts: Vec<SentPart>,
    at_the_remotes: BTreeSet<String>,
}

impl From<program_until_a_signal::Failure> for Failure {
    fn from(cause: program_until_a_signal::Failure) -> Self {
        match cause {
            program_until_a_signal::Failure::NotRun(cause) => Self::NotRun(cause),
            program_until_a_signal::Failure::NotOverWithin(time) => Self::NotOverWithin(time),
            program_until_a_signal::Failure::Signal(signal) => Self::Signal(signal),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(cause: io::Error) -> Self {
        Self::NotRun(cause)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRun(cause) => {
                write!(formatter, "The code could not be read with git: {cause}")
            }
            Self::NotOverWithin(time) => write!(
                formatter,
                "A command of git was not over within {} seconds.",
                time.as_secs()
            ),
            Self::Signal(signal) => write!(formatter, "{signal} came before the code was read."),
            Self::NoRepository => {
                formatter.write_str("This folder is in no repository of git with files.")
            }
            Self::NoCommit => formatter.write_str("This repository has no commit."),
            Self::NoRemote => formatter.write_str(
                "This repository has no remote named \"origin\", whose address names the repository for the other computers.",
            ),
            Self::NameOfAnotherForm => formatter.write_str(
                "The address of \"origin\" ends with no name of 1 to 100 letters, digits, dots, hyphens and underscores.",
            ),
            Self::NoCommitMade(folder) => write!(
                formatter,
                "git could not put the files of {} into a commit. `git add --all --dry-run` in it says why.",
                folder.display()
            ),
            Self::BranchesNotTold(folder) => write!(
                formatter,
                "The remote \"origin\" of {} did not tell its branches. `git ls-remote origin` in it says why.",
                folder.display()
            ),
            Self::PathOfAnotherForm(folder) => write!(
                formatter,
                "The path of the repository {} is no text in UTF-8.",
                folder.display()
            ),
            Self::TooManyParts => write!(
                formatter,
                "The checkout holds more than {MOST_PARTS} repositories, with itself."
            ),
            Self::NoBundle => {
                formatter.write_str("git could not gather the commits that the remote lacks.")
            }
            Self::TooLarge(bytes) => write!(
                formatter,
                "What the remote lacks has {bytes} bytes, and a check takes {MOST_BYTES_OF_A_BUNDLE} at most. A push makes it smaller."
            ),
        }
    }
}

fn name_in(address: &str) -> Option<String> {
    let last = address.trim_end_matches('/').rsplit(['/', ':']).next()?;
    let name = last.strip_suffix(".git").unwrap_or(last);
    is_a_name(name).then(|| name.to_owned())
}

fn path_within(root: &Path, folder: &Path) -> Result<String, Failure> {
    match folder.strip_prefix(root).map(Path::to_str) {
        Ok(Some("")) => Ok(THE_CHECKOUT.to_owned()),
        Ok(Some(path)) => Ok(path.to_owned()),
        Ok(None) | Err(_) => Err(Failure::PathOfAnotherForm(folder.to_owned())),
    }
}

impl Gathered {
    fn add(&mut self, part: SentPart) -> Result<(), Failure> {
        if self.parts.len() == MOST_PARTS {
            return Err(Failure::TooManyParts);
        }
        self.parts.push(part);
        Ok(())
    }

    fn all_from(root: &Path, between: &Between, signals: &EndingSignals) -> Result<Self, Failure> {
        let mut gathered = Self {
            parts: Vec::new(),
            at_the_remotes: BTreeSet::new(),
        };
        let mut known_to_others = Vec::new();
        let mut left = vec![(root.to_owned(), true)];
        while let Some((folder, is_known_to_others)) = left.pop() {
            let made = between
                .commit_of_the_files_in(&folder, signals)?
                .ok_or_else(|| Failure::NoCommitMade(folder.clone()))?;
            gathered.add(SentPart {
                path: path_within(root, &folder)?,
                commit: made.commit,
            })?;
            for within in made.repositories_within.into_iter().rev() {
                let path = folder.join(within.path);
                if path.join(".git").exists() {
                    left.push((
                        path,
                        is_known_to_others && within.is_named_by_the_commit_before,
                    ));
                }
            }
            if is_known_to_others {
                known_to_others.push(folder);
            }
        }
        for folder in known_to_others {
            if address_of_the_remote_of(&folder, signals)?.is_some() {
                let commits = commits_at_the_remote_of(&folder, signals)?
                    .ok_or(Failure::BranchesNotTold(folder))?;
                gathered.at_the_remotes.extend(commits);
            }
        }
        Ok(gathered)
    }

    fn branches_that_the_remotes_lack(
        &self,
        between: &Between,
        signals: &EndingSignals,
    ) -> Result<Vec<String>, Failure> {
        let mut branches = Vec::new();
        for (number, part) in self.parts.iter().enumerate() {
            let first_that_they_lack = text_of(
                between
                    .git()
                    .args(["rev-list", "--max-count=1", &part.commit, "--not"])
                    .args(&self.at_the_remotes),
                signals,
            )?
            .ok_or(Failure::NoBundle)?;
            if !first_that_they_lack.is_empty() {
                let branch = branch_of_the_part(number);
                text_of(
                    between.git().args(["update-ref", &branch, &part.commit]),
                    signals,
                )?
                .ok_or(Failure::NoBundle)?;
                branches.push(branch);
            }
        }
        Ok(branches)
    }

    fn bundle(
        &self,
        between: &Between,
        signals: &EndingSignals,
    ) -> Result<Option<String>, Failure> {
        let branches = self.branches_that_the_remotes_lack(between, signals)?;
        if branches.is_empty() {
            return Ok(None);
        }
        let file = between.bundle();
        text_of(
            between
                .git()
                .args(["bundle", "create", "--quiet"])
                .arg(&file)
                .args(branches)
                .arg("--not")
                .args(&self.at_the_remotes),
            signals,
        )?
        .ok_or(Failure::NoBundle)?;
        let length = fs::metadata(&file)?.len();
        if length > MOST_BYTES_OF_A_BUNDLE {
            return Err(Failure::TooLarge(length));
        }
        Ok(Some(STANDARD.encode(fs::read(file)?)))
    }
}

pub fn of_the_checkout_around(folder: &Path, signals: &EndingSignals) -> Result<SentCode, Failure> {
    let root = line_of(
        git_in(folder).args(["rev-parse", "--show-toplevel"]),
        signals,
    )?
    .map(|path| PathBuf::from(OsString::from_vec(path)))
    .ok_or(Failure::NoRepository)?;
    let address = address_of_the_remote_of(&root, signals)?.ok_or(Failure::NoRemote)?;
    let repository = name_in(&address).ok_or(Failure::NameOfAnotherForm)?;
    let commit = text_of(
        git_in(&root).args(["rev-parse", "--verify", "--quiet", "HEAD^{commit}"]),
        signals,
    )?
    .ok_or(Failure::NoCommit)?;
    let between = Between::made_for(&commit, signals)?;
    let gathered = Gathered::all_from(&root, &between, signals)?;
    Ok(SentCode {
        repository,
        bundle: gathered.bundle(&between, signals)?,
        parts: gathered.parts,
    })
}
