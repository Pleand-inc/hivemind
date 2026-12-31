use std::env;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::check::Check;
use crate::closed_place::{self, ClosedPlace};
use crate::line_of_the_checks::{Reason, ToldCheck};
use crate::step_of_a_check::{End, Step};

const LONGEST_MAKING: Duration = Duration::from_secs(600);
const MOST_BYTES_OF_A_PATH: usize = 10_000;
const BEGINNING_OF_A_VARIABLE_OF_GIT: &[u8] = b"GIT_";
const LENGTH_OF_A_COMMIT_IN_SHA_1: usize = 40;

#[derive(Debug)]
pub enum NoCode {
    Returned(Reason),
    TheCheckIsOver,
}

impl From<io::Error> for NoCode {
    fn from(_: io::Error) -> Self {
        Self::Returned(Reason::NotPrepared)
    }
}

pub struct CheckAtWork {
    pub check: Check,
    pub checkout: PathBuf,
    pub place: ClosedPlace,
    pub told: ToldCheck,
}

fn git_in(folder: &Path) -> Command {
    let mut git = Command::new("git");
    for (name, _) in env::vars_os() {
        if name.as_bytes().starts_with(BEGINNING_OF_A_VARIABLE_OF_GIT) {
            git.env_remove(name);
        }
    }
    git.arg("-C").arg(folder).env("GIT_TERMINAL_PROMPT", "0");
    git
}

fn git_without_settings_in(folder: &Path) -> Command {
    let mut git = git_in(folder);
    git.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null");
    git
}

fn name_of_the_part(number: usize) -> String {
    format!("refs/heads/part-{number}")
}

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

impl CheckAtWork {
    fn step_after(&mut self, command: &mut Command) -> Result<(Step, bool), NoCode> {
        let mut step = Step::begun_with(command, self.told.time_left_of(LONGEST_MAKING))?;
        match step.end(&mut self.told)? {
            End::WithStatus(status) => Ok((step, status.success())),
            End::PastItsLimits => Err(NoCode::Returned(Reason::NotPrepared)),
            End::TheCheckIsOver => Err(NoCode::TheCheckIsOver),
        }
    }

    pub fn does(&mut self, command: &mut Command) -> Result<bool, NoCode> {
        self.step_after(command).map(|(_, succeeded)| succeeded)
    }

    fn has_to_do(&mut self, command: &mut Command) -> Result<(), NoCode> {
        if self.does(command)? {
            Ok(())
        } else {
            Err(NoCode::Returned(Reason::NotPrepared))
        }
    }

    fn word_of_the_format(&self) -> &'static str {
        if self
            .check
            .parts
            .iter()
            .all(|part| part.commit.len() == LENGTH_OF_A_COMMIT_IN_SHA_1)
        {
            "--object-format=sha1"
        } else {
            "--object-format=sha256"
        }
    }

    fn repositories(&self) -> Vec<PathBuf> {
        let Ok(checkout) = fs::canonicalize(&self.checkout) else {
            return Vec::new();
        };
        self.check
            .parts
            .iter()
            .filter_map(|part| fs::canonicalize(checkout.join(&part.path)).ok())
            .filter(|repository| repository.starts_with(&checkout))
            .collect()
    }

    fn between(&self) -> PathBuf {
        self.place.folder.join("between")
    }

    fn commits(&self) -> PathBuf {
        self.place.folder.join("commits")
    }

    fn make_the_repository_between(&mut self) -> Result<(), NoCode> {
        let between = self.between();
        fs::create_dir(&between)?;
        self.has_to_do(
            git_without_settings_in(&between)
                .args(["init", "--quiet", "--bare"])
                .arg(self.word_of_the_format()),
        )?;
        let mut folders = Vec::new();
        for repository in self.repositories() {
            let (step, found) = self.step_after(git_in(&repository).args([
                "rev-parse",
                "--path-format=absolute",
                "--git-path",
                "objects",
            ]))?;
            if found {
                folders.extend(step.last_of_the_output(MOST_BYTES_OF_A_PATH)?);
            }
        }
        fs::write(between.join("objects/info/alternates"), folders)?;
        Ok(())
    }

    fn takes_the_bundle_in(&mut self) -> Result<bool, NoCode> {
        let Some(bytes) = &self.check.bundle else {
            return Ok(true);
        };
        let bundle = self.between().join("sent.bundle");
        fs::write(&bundle, bytes)?;
        self.does(
            git_without_settings_in(&self.between())
                .args(["fetch", "--quiet", "--no-tags"])
                .arg(bundle)
                .arg("+refs/*:refs/sent/*"),
        )
    }

    fn holds_each_commit(&mut self) -> Result<bool, NoCode> {
        if !self.takes_the_bundle_in()? {
            return Ok(false);
        }
        for (number, part) in self.check.parts.clone().iter().enumerate() {
            let is_here = self.does(git_without_settings_in(&self.between()).args([
                "update-ref",
                &name_of_the_part(number),
                &part.commit,
            ]))?;
            if !is_here {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn fetch_from_the_remotes(&mut self) -> Result<(), NoCode> {
        for repository in self.repositories() {
            self.does(git_in(&repository).args([
                "-c",
                "gc.auto=0",
                "-c",
                "maintenance.auto=false",
                "fetch",
                "--quiet",
                "--no-recurse-submodules",
            ]))?;
        }
        Ok(())
    }

    fn gather_the_commits(&mut self) -> Result<(), NoCode> {
        self.make_the_repository_between()?;
        if !self.holds_each_commit()? {
            self.fetch_from_the_remotes()?;
            if !self.holds_each_commit()? {
                return Err(NoCode::Returned(Reason::CodeNotHere));
            }
        }
        self.has_to_do(
            git_without_settings_in(&self.between())
                .args(["clone", "--quiet", "--bare", "--depth", "1"])
                .args(["--no-single-branch", "--no-local", "--no-tags", "."])
                .arg(self.commits()),
        )?;
        closed_place::remove(&self.between())?;
        Ok(())
    }

    fn acts_that_place(&self, number: usize, path: &str) -> Result<[Vec<String>; 3], NoCode> {
        let commits = self.commits();
        let commits = commits
            .to_str()
            .ok_or(NoCode::Returned(Reason::NotPrepared))?;
        let folder = format!("./{path}");
        let name = name_of_the_part(number);
        let format = self.word_of_the_format();
        let fetch = ["fetch", "--quiet", "--no-tags", "--depth", "1"];
        Ok([
            words(&["git", "init", "--quiet", format, &folder]),
            [
                words(&["git", "-C", &folder]),
                words(&fetch),
                words(&[commits, &name]),
            ]
            .concat(),
            words(&[
                "git",
                "-C",
                &folder,
                "checkout",
                "--quiet",
                "--detach",
                "FETCH_HEAD",
            ]),
        ])
    }

    pub fn put_its_code_in_place(&mut self) -> Result<(), NoCode> {
        self.gather_the_commits()?;
        for (number, part) in self.check.parts.clone().iter().enumerate() {
            for act in self.acts_that_place(number, &part.path)? {
                let mut command = self.place.command(&act);
                if !self.does(&mut command)? {
                    return Err(NoCode::Returned(Reason::CodeNotPlaced));
                }
            }
        }
        closed_place::remove(&self.commits())?;
        Ok(())
    }
}
