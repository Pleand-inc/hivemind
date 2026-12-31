use std::ffi::OsString;
use std::fs::{self, File, FileTimes};
use std::io::{self, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use tempfile::TempDir;

use crate::ending_signals::EndingSignals;
use crate::git::{git_in, git_without_settings_in, word_for_commits_of};
use crate::program_until_a_signal::{Failure, run};

const LONGEST_COMMAND: Duration = Duration::from_secs(600);
const BEGINNING_OF_THE_NAME: &str = "hivemind-";
const NAME: &str = "hivemind";
const ADDRESS: &str = "hivemind@localhost";
const MESSAGE: &str = "The files of a checkout";
const MODE_OF_A_REPOSITORY: &str = "160000";
const SETTINGS_THAT_KEEP_THE_CHECKOUT: [&str; 8] = [
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.splitIndex=false",
    "-c",
    "core.safecrlf=false",
    "-c",
    "core.hooksPath=/dev/null",
];

pub struct Between(TempDir);

pub struct RepositoryWithin {
    pub path: PathBuf,
    pub is_named_by_the_commit_before: bool,
}

pub struct CommitOfTheFiles {
    pub commit: String,
    pub repositories_within: Vec<RepositoryWithin>,
}

pub fn line_of(command: &mut Command, signals: &EndingSignals) -> Result<Option<Vec<u8>>, Failure> {
    let ended = run(command, LONGEST_COMMAND, signals)?;
    let mut line = ended.output;
    if line.last() == Some(&b'\n') {
        line.pop();
    }
    Ok(ended.succeeded.then_some(line))
}

pub fn text_of(command: &mut Command, signals: &EndingSignals) -> Result<Option<String>, Failure> {
    line_of(command, signals)?
        .map(|line| String::from_utf8(line).map_err(io::Error::other))
        .transpose()
        .map_err(Failure::NotRun)
}

fn path_of_git(name: &str, repository: &Path, signals: &EndingSignals) -> Result<PathBuf, Failure> {
    line_of(
        git_in(repository).args(["rev-parse", "--path-format=absolute", "--git-path", name]),
        signals,
    )?
    .map(|path| PathBuf::from(OsString::from_vec(path)))
    .ok_or_else(|| Failure::NotRun(io::Error::other("git named no folder of its own")))
}

fn append(bytes: &[u8], file: &Path) -> io::Result<()> {
    File::options()
        .create(true)
        .append(true)
        .open(file)?
        .write_all(bytes)
}

fn copy_with_its_time(from: &Path, to: &Path) -> io::Result<()> {
    let written = fs::metadata(from)?.modified()?;
    fs::copy(from, to)?;
    File::options()
        .write(true)
        .open(to)?
        .set_times(FileTimes::new().set_modified(written))
}

fn repositories_in(index: &[u8]) -> Vec<PathBuf> {
    index
        .split(|byte| *byte == 0)
        .filter(|entry| entry.starts_with(MODE_OF_A_REPOSITORY.as_bytes()))
        .filter_map(|entry| {
            let tab = entry.iter().position(|byte| *byte == b'\t')?;
            let path = entry.get(tab + 1..)?;
            Some(PathBuf::from(OsString::from_vec(path.to_vec())))
        })
        .collect()
}

impl Between {
    pub fn made_for(commit: &str, signals: &EndingSignals) -> Result<Self, Failure> {
        let folder = tempfile::Builder::new()
            .prefix(BEGINNING_OF_THE_NAME)
            .tempdir()?;
        let between = Self(folder);
        fs::create_dir(between.repository())?;
        let made = run(
            between.git().args([
                "init",
                "--quiet",
                "--bare",
                word_for_commits_of(std::iter::once(commit.len())),
            ]),
            LONGEST_COMMAND,
            signals,
        )?;
        if made.succeeded {
            Ok(between)
        } else {
            Err(io::Error::other("git made no repository in the temporary folder").into())
        }
    }

    fn repository(&self) -> PathBuf {
        self.0.path().join("between")
    }

    fn objects(&self) -> PathBuf {
        self.repository().join("objects")
    }

    fn index(&self) -> PathBuf {
        self.0.path().join("index")
    }

    #[must_use]
    pub fn bundle(&self) -> PathBuf {
        self.0.path().join("bundle")
    }

    #[must_use]
    pub fn git(&self) -> Command {
        git_without_settings_in(&self.repository())
    }

    fn read_the_commits_of(
        &self,
        repository: &Path,
        signals: &EndingSignals,
    ) -> Result<(), Failure> {
        let objects = path_of_git("objects", repository, signals)?;
        let line = [objects.as_os_str().as_bytes(), b"\n"].concat();
        append(&line, &self.objects().join("info/alternates"))?;
        let shallow = path_of_git("shallow", repository, signals)?;
        if shallow.exists() {
            append(&fs::read(shallow)?, &self.repository().join("shallow"))?;
        }
        Ok(())
    }

    fn take_the_index_of(&self, repository: &Path, signals: &EndingSignals) -> Result<(), Failure> {
        let index = path_of_git("index", repository, signals)?;
        if self.index().exists() {
            fs::remove_file(self.index())?;
        }
        if index.exists() {
            copy_with_its_time(&index, &self.index())?;
        }
        Ok(())
    }

    fn git_beside(&self, repository: &Path) -> Command {
        let mut git = git_in(repository);
        git.args(SETTINGS_THAT_KEEP_THE_CHECKOUT)
            .env("GIT_INDEX_FILE", self.index())
            .env("GIT_OBJECT_DIRECTORY", self.objects());
        for role in ["AUTHOR", "COMMITTER"] {
            git.env(format!("GIT_{role}_NAME"), NAME)
                .env(format!("GIT_{role}_EMAIL"), ADDRESS);
        }
        git
    }

    pub fn commit_of_the_files_in(
        &self,
        repository: &Path,
        signals: &EndingSignals,
    ) -> Result<Option<CommitOfTheFiles>, Failure> {
        self.read_the_commits_of(repository, signals)?;
        self.take_the_index_of(repository, signals)?;
        let of = |words: &[&str]| text_of(self.git_beside(repository).args(words), signals);
        let (Some(before), Some(_)) = (of(&["rev-parse", "HEAD"])?, of(&["add", "--all"])?) else {
            return Ok(None);
        };
        let Some(tree) = of(&["write-tree"])? else {
            return Ok(None);
        };
        let commit = if of(&["rev-parse", "HEAD^{tree}"])?.as_ref() == Some(&tree) {
            before
        } else {
            match of(&["commit-tree", "-p", &before, "-m", MESSAGE, &tree])? {
                Some(commit) => commit,
                None => return Ok(None),
            }
        };
        let listed_by = |words: &[&str]| {
            run(
                self.git_beside(repository).args(words),
                LONGEST_COMMAND,
                signals,
            )
            .map(|listed| repositories_in(&listed.output))
        };
        let named = listed_by(&["ls-tree", "-r", "-z", "HEAD"])?;
        let within = listed_by(&["ls-files", "--stage", "-z"])?;
        Ok(Some(CommitOfTheFiles {
            commit,
            repositories_within: within
                .into_iter()
                .map(|path| RepositoryWithin {
                    is_named_by_the_commit_before: named.contains(&path),
                    path,
                })
                .collect(),
        }))
    }
}
