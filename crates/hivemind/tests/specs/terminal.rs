#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use serde::Deserialize;
use tempfile::TempDir;

use crate::processes::{end_what_is_left_of, those_that_sleep_of};

pub const HOLDER: &str = "HANJI_HOLDER";
pub const NEVER_ENDS: &str = "trap '' 1 2 15\ncat > /dev/null\nexec sleep 20";
const PROGRAM_OF_A_TERMINAL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/specs/program-of-a-terminal.sh"
);
const KEEPS_ITS_INPUT: &str = r#"{ cat; echo; } >> "$here/inputs""#;

pub struct TestTerminal {
    folder: TempDir,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Told {
    pub asked: String,
    pub place: String,
}

pub fn told(asked: &str, place: &str) -> Told {
    Told {
        asked: asked.to_owned(),
        place: place.to_owned(),
    }
}

pub fn told_no_work() -> Told {
    told("", "")
}

fn has_passed_the_check_of_a_new_program() {
    let status = Command::new(PROGRAM_OF_A_TERMINAL).status().unwrap();
    assert!(status.success());
}

pub fn put_the_program_into(folder: &Path, name: &str, manner: &str) {
    has_passed_the_check_of_a_new_program();
    fs::write(folder.join("manner"), manner).unwrap();
    symlink(PROGRAM_OF_A_TERMINAL, folder.join(name)).unwrap();
}

fn lines_of(file: &Path) -> Vec<String> {
    fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

pub fn starts_in(folder: &Path) -> Vec<String> {
    lines_of(&folder.join("starts"))
}

impl TestTerminal {
    pub fn whose_program_does(manner: &str) -> Self {
        let folder = TempDir::new().unwrap();
        put_the_program_into(folder.path(), "P", manner);
        Self { folder }
    }

    pub fn whose_program_keeps_its_input_and(manner: &str) -> Self {
        Self::whose_program_does(&format!("{KEEPS_ITS_INPUT}\n{manner}"))
    }

    pub fn new() -> Self {
        Self::whose_program_does(KEEPS_ITS_INPUT)
    }

    pub fn folder(&self) -> &Path {
        self.folder.path()
    }

    pub fn program(&self) -> PathBuf {
        self.folder().join("P")
    }

    pub fn starts(&self) -> Vec<String> {
        starts_in(self.folder())
    }

    pub fn told(&self) -> Vec<Told> {
        let told: Vec<_> = lines_of(&self.folder().join("inputs"))
            .iter()
            .map(|input| serde_json::from_str(input).unwrap())
            .collect();
        assert_eq!(told.len(), self.starts().len());
        told
    }

    pub fn kept(&self, name: &str) -> String {
        fs::read_to_string(self.folder().join(name)).unwrap()
    }

    pub fn time_since_the_only_start(&self) -> Duration {
        let now = SystemTime::now();
        assert_eq!(self.starts().len(), 1);
        let file = fs::metadata(self.folder().join("starts")).unwrap();
        now.duration_since(file.modified().unwrap()).unwrap()
    }
}

impl Drop for TestTerminal {
    fn drop(&mut self) {
        let left = lines_of(&self.folder().join("left"));
        let started = [self.starts(), left].concat();
        end_what_is_left_of(&those_that_sleep_of(&started));
    }
}
