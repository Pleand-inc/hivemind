#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::agent::write_a_program;
use crate::computer::{give, text_of};
use crate::releases::{
    INSTALLING_THE_ARCHIVE, NOTICES, STARTING_ON_LINUX, WRITING_THE_INSTALL_SCRIPT,
    step_of_the_release,
};
use crate::repository::root;

const VERSION: &str = "0.1.0";
const FOR_THIS_COMPUTER: &str = if cfg!(target_os = "macos") {
    "macos"
} else if cfg!(target_arch = "aarch64") {
    "linux-arm64"
} else {
    "linux-amd64"
};

type Change = fn(&Path);

struct Trial {
    folder: TempDir,
}

fn program_of(version: &str) -> String {
    format!("#!/bin/sh\necho 'hivemind {version}'\n")
}

impl Trial {
    fn of_an_archive_that(changes: impl Fn(&Path)) -> Self {
        let trial = Self {
            folder: TempDir::new().unwrap(),
        };
        for below in ["files", "notices", "packed", "temporary", "home"] {
            fs::create_dir(trial.path(below)).unwrap();
        }
        symlink(root().join("release"), trial.path("release")).unwrap();
        let packed = trial.path("packed");
        write_a_program(&packed.join("hivemind"), &program_of(VERSION));
        for folder in ["notices", "packed"] {
            fs::write(trial.path(folder).join(NOTICES), "the notices").unwrap();
        }
        changes(&packed);
        let names = fs::read_dir(&packed)
            .unwrap()
            .map(|entry| entry.unwrap().file_name());
        let made = Command::new("tar")
            .env("COPYFILE_DISABLE", "1")
            .arg("-czf")
            .arg(trial.path(&format!("files/hivemind-{FOR_THIS_COMPUTER}.tar.gz")))
            .arg("-C")
            .arg(&packed)
            .args(names)
            .output()
            .unwrap();
        assert!(made.status.success(), "{}", text_of(&made));
        let written = trial.does(WRITING_THE_INSTALL_SCRIPT);
        assert!(written.status.success(), "{}", text_of(&written));
        trial
    }

    fn path(&self, below: &str) -> PathBuf {
        self.folder.path().join(below)
    }

    fn does(&self, step: &str) -> Output {
        step_of_the_release(FOR_THIS_COMPUTER, step, self.folder.path())
            .env("VERSION", VERSION)
            .env("ARCHIVE", format!("hivemind-{FOR_THIS_COMPUTER}.tar.gz"))
            .env("HOME", self.path("home"))
            .env("TMPDIR", self.path("temporary"))
            .env("GITHUB_OUTPUT", self.path("told"))
            .output()
            .unwrap()
    }

    fn starts_the_program_at(&self, place: &str, version: &str) -> Output {
        step_of_the_release("linux-amd64", STARTING_ON_LINUX, self.folder.path())
            .env("PLACE", place)
            .env("VERSION", version)
            .output()
            .unwrap()
    }

    fn count_of_files_in(&self, folder: &str) -> usize {
        fs::read_dir(self.path(folder)).unwrap().count()
    }
}

#[test]
fn an_archive_that_can_be_released() {
    let trial = Trial::of_an_archive_that(|_| {});

    let tried = trial.does(INSTALLING_THE_ARCHIVE);

    assert_eq!(tried.status.code(), Some(0), "{}", text_of(&tried));
    let told = fs::read_to_string(trial.path("told")).unwrap();
    let place = told.strip_prefix("place=").unwrap().trim_end();
    assert!(Path::new(place).starts_with(trial.path("temporary")));
    let started = trial.starts_the_program_at(place, VERSION);
    assert_eq!(started.status.code(), Some(0), "{}", text_of(&started));
    let of_another_version = trial.starts_the_program_at(place, "0.2.0");
    assert!(!of_another_version.status.success());
    assert_eq!(trial.count_of_files_in("temporary"), 1);
    assert_eq!(trial.count_of_files_in("home"), 0);
}

#[test]
fn an_archive_that_cannot_be_released() {
    let changes: [(&str, Change); 6] = [
        (
            "does not hold the program and the notices alone",
            |packed| {
                fs::write(packed.join("other"), "").unwrap();
            },
        ),
        (
            "does not hold the program and the notices alone",
            |packed| {
                fs::write(packed.join("._hivemind"), "").unwrap();
            },
        ),
        (
            "does not hold the program and the notices alone",
            |packed| {
                fs::remove_file(packed.join(NOTICES)).unwrap();
            },
        ),
        ("its program cannot be executed", |packed| {
            give(&packed.join("hivemind"), 0o644);
        }),
        ("its notices are not those of the release", |packed| {
            fs::write(packed.join(NOTICES), "other notices").unwrap();
        }),
        ("its installation failed", |packed| {
            write_a_program(&packed.join("hivemind"), &program_of("0.2.0"));
        }),
    ];
    for (reason, change) in changes {
        let trial = Trial::of_an_archive_that(change);

        let tried = trial.does(INSTALLING_THE_ARCHIVE);

        assert!(!tried.status.success(), "{reason}");
        let said = text_of(&tried);
        assert!(said.contains(reason), "{reason}: {said}");
        assert!(!trial.path("told").exists(), "{reason}");
        assert_eq!(trial.count_of_files_in("temporary"), 0, "{reason}");
    }
}
