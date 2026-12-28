#![cfg(test)]

use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use hivemind::key;
use hivemind::own_folder::OwnFolder;
use hivemind::pull_request::PullRequest;
use hivemind::record::{Record, State};
use hivemind::requests::SessionStep;
use hivemind::settings::{self, Settings};
use hivemind::steps::Steps;
use tempfile::TempDir;

use crate::work::id_of;

pub const PROGRAM: &str = env!("CARGO_BIN_EXE_hivemind");

pub struct Computer {
    home: TempDir,
}

pub fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

pub fn give(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

pub fn text_of(output: &Output) -> String {
    [&output.stdout, &output.stderr]
        .map(|bytes| String::from_utf8(bytes.clone()).unwrap())
        .concat()
}

pub fn output_with(command: &mut Command, input: &[u8]) -> Output {
    let mut started = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    started.stdin.take().unwrap().write_all(input).unwrap();
    started.wait_with_output().unwrap()
}

fn record_after_the_start_of(work: &str, state: State) -> Record {
    Record {
        id: id_of(work),
        asks: "Move the button to the left".to_owned(),
        state,
        told: true,
        steps: Steps::default(),
    }
}

impl Computer {
    pub fn new() -> Self {
        Self {
            home: TempDir::new().unwrap(),
        }
    }

    pub fn with_the_key(key: &str) -> Self {
        let computer = Self::new();
        assert_eq!(computer.set_key(key.as_bytes()).status.code(), Some(0));
        computer
    }

    pub fn with_settings(text: &str) -> Self {
        let computer = Self::new();
        fs::create_dir(computer.folder()).unwrap();
        fs::write(computer.settings_file(), text).unwrap();
        computer
    }

    pub fn replace_in_the_settings(&self, from: &str, to: &str) {
        let settings = fs::read_to_string(self.settings_file()).unwrap();
        assert!(settings.contains(from));
        fs::write(self.settings_file(), settings.replace(from, to)).unwrap();
    }

    pub fn took(&self, work: &str, asks: &str) {
        let record = Record {
            id: id_of(work),
            asks: asks.to_owned(),
            state: State::Starting,
            told: false,
            steps: Steps::default(),
        };
        record.write(&self.own()).unwrap();
    }

    pub fn told_the_start_of(&self, work: &str, state: State) {
        record_after_the_start_of(work, state)
            .write(&self.own())
            .unwrap();
    }

    pub fn kept_pull_requests_of(&self, work: &str, count: usize) {
        let mut steps = Steps::default();
        for number in 1..=count {
            let address = format!("https://code.example/ada/engine/pull/{number}");
            steps.keep(&SessionStep::PullRequestOpened {
                address: PullRequest::try_from(address).unwrap(),
            });
        }
        let record = Record {
            steps,
            ..record_after_the_start_of(work, State::Started)
        };
        record.write(&self.own()).unwrap();
    }

    pub fn shown(&self, word: impl AsRef<OsStr>) -> Output {
        self.at_home(PROGRAM)
            .args(["work", "show"])
            .arg(word)
            .output()
            .unwrap()
    }

    pub fn record_file(&self, work: &str) -> PathBuf {
        self.folder().join("works").join(format!("{work}.json"))
    }

    pub fn home(&self) -> &Path {
        self.home.path()
    }

    pub fn own(&self) -> OwnFolder {
        OwnFolder::of(self.home.path())
    }

    pub fn folder(&self) -> PathBuf {
        self.home.path().join(".hivemind")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.folder().join("settings.json")
    }

    pub fn key_file(&self) -> PathBuf {
        self.folder().join("key")
    }

    pub fn at_home(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command.env("HOME", self.home.path());
        command
    }

    pub fn set_key(&self, input: &[u8]) -> Output {
        output_with(self.at_home(PROGRAM).args(["key", "set"]), input)
    }

    pub fn key(&self) -> String {
        key::of_this_computer(&self.own())
            .map(|key| key.text().to_owned())
            .unwrap()
    }

    pub fn settings(&self) -> Settings {
        settings::of_this_computer(&self.own()).unwrap()
    }

    pub fn refusal_of_the_settings(&self) -> String {
        settings::of_this_computer(&self.own())
            .unwrap_err()
            .to_string()
    }
}
