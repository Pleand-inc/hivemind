#![cfg(test)]

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use hivemind::key;
use hivemind::list_of_sessions::Session;
use hivemind::own_folder::OwnFolder;
use hivemind::process::Process;
use hivemind::pull_request::PullRequest;
use hivemind::record::{self, Record, State};
use hivemind::requests::SessionStep;
use hivemind::settings::{self, Settings};
use hivemind::steps::Steps;
use tempfile::TempDir;

use crate::processes::{end_what_is_left_of, processes_with_the_file, wait_until};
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

pub fn address_with(number: usize) -> String {
    format!("https://code.example/ada/engine/pull/{number}")
}

fn record_after_the_start_of(work: &str, state: State) -> Record {
    Record {
        id: id_of(work),
        asks: "Move the button to the left".to_owned(),
        state,
        told: true,
        session: None,
        ends_at: None,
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

    pub fn takes_no_work(&self) {
        self.replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    }

    pub fn allows_at_work(&self, sessions: u64) {
        self.replace_in_the_settings(
            r#""take":true"#,
            &format!(r#""take":true,"concurrent":{sessions}"#),
        );
    }

    pub fn took(&self, work: &str, asks: &str) {
        let record = Record {
            id: id_of(work),
            asks: asks.to_owned(),
            state: State::Starting,
            told: false,
            session: None,
            ends_at: None,
            steps: Steps::default(),
        };
        record.write(&self.own()).unwrap();
    }

    pub fn holds_a_session_of(&self, work: &str, process: Process) {
        let record = Record {
            session: Some(Session {
                id: "7c5dcf5d".to_owned(),
                process,
            }),
            ..record_after_the_start_of(work, State::Started)
        };
        record.write(&self.own()).unwrap();
    }

    pub fn record_of(&self, work: &str) -> Record {
        record::of_the_work(&self.own(), id_of(work))
            .unwrap()
            .unwrap()
    }

    pub fn told_the_start_of(&self, work: &str, state: State) {
        record_after_the_start_of(work, state)
            .write(&self.own())
            .unwrap();
    }

    pub fn holds_the_id_of_a_session_of(&self, work: &str, id: &str) {
        self.told_the_start_of(work, State::Started);
        self.change_the_record_of(work, |record| {
            record.session = Some(Session {
                id: id.to_owned(),
                process: Process {
                    number: 1,
                    began: 1,
                    boot: None,
                },
            });
        });
    }

    pub fn kept_pull_requests_of(&self, work: &str, count: usize) {
        self.told_the_start_of(work, State::Started);
        self.keeps_pull_requests_of(work, count);
    }

    pub fn keeps_pull_requests_of(&self, work: &str, count: usize) {
        self.change_the_record_of(work, |record| {
            for number in 1..=count {
                record.steps.keep(&SessionStep::PullRequestOpened {
                    address: PullRequest::try_from(address_with(number)).unwrap(),
                });
            }
        });
    }

    pub fn change_the_record_of(&self, work: &str, change: impl FnOnce(&mut Record)) {
        let mut record = self.record_of(work);
        change(&mut record);
        record.write(&self.own()).unwrap();
    }

    pub fn cannot_write_the_record_of(&self, work: &str) -> PathBuf {
        let folder = self.record_file(work).with_extension("json.new");
        fs::create_dir(&folder).unwrap();
        folder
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

    pub fn whose_list_is(self, program: &Path) -> Self {
        self.replace_in_the_settings(
            r#""take":true"#,
            &format!(r#""take":true,"sessions":[{program:?}]"#),
        );
        self
    }

    pub fn ends_sessions_with(&self, words: &[&str]) {
        self.replace_in_the_settings(
            r#""take":true"#,
            &format!(r#""take":true,"stop":{words:?}"#),
        );
    }

    pub fn file_of_the_last_round(&self) -> PathBuf {
        self.folder().join("round.json")
    }

    pub fn text_of_the_last_round(&self) -> String {
        fs::read_to_string(self.file_of_the_last_round()).unwrap_or_default()
    }

    pub fn holds_a_round_that_ended_at(&self, time: SystemTime, pause: u64) {
        let at = time.duration_since(UNIX_EPOCH).unwrap().as_millis();
        fs::write(
            self.file_of_the_last_round(),
            format!(r#"{{"at":{at},"pause":{pause},"failed":0,"met":""}}"#),
        )
        .unwrap();
    }

    pub fn waits_until_no_run_is_at_work(&self) {
        wait_until("the end of the run", || {
            !self.own().holds_a_lock("lock").unwrap()
        });
    }

    fn waits_for_the_end_of_a_round_other_than(&self, before: &str) {
        wait_until("the end of the round", || {
            let met = self.text_of_the_last_round();
            met != before && !met.contains("did not end yet")
        });
        self.waits_until_no_run_is_at_work();
    }

    pub fn waits_for_the_end_of_the_round(&self) {
        self.waits_for_the_end_of_a_round_other_than("");
    }

    pub fn waits_for_a_further_round(&self) {
        self.waits_for_the_end_of_a_round_other_than(&self.text_of_the_last_round());
    }

    pub fn folder_of_the_companions(&self) -> PathBuf {
        self.folder().join("companions")
    }

    pub fn lock_of_the_companion_of(&self, session: &Process) -> PathBuf {
        self.folder_of_the_companions()
            .join(format!("{}-{}.lock", session.number, session.began))
    }

    pub fn folder_of_the_watchers(&self) -> PathBuf {
        self.folder().join("sessions")
    }

    pub fn lock_of_the_watcher_of(&self, work: &str) -> PathBuf {
        self.folder_of_the_watchers().join(format!("{work}.lock"))
    }

    pub fn holds_the_lock_of_the_watcher_of(&self, work: &str) -> File {
        let name = self.lock_of_the_watcher_of(work);
        let name = name.file_name().unwrap().to_str().unwrap();
        let watchers = self.own().folder("sessions");
        watchers.lock_unless_held(name).unwrap().unwrap()
    }

    pub fn watchers_of(&self, work: &str) -> Vec<String> {
        processes_with_the_file(&self.lock_of_the_watcher_of(work))
    }

    pub fn watcher_of(&self, work: &str) -> String {
        let mut watchers = self.watchers_of(work);
        let watcher = watchers.pop().unwrap();
        assert_eq!(watchers, [""; 0]);
        watcher
    }
}

impl Drop for Computer {
    fn drop(&mut self) {
        for folder in [
            self.folder_of_the_companions(),
            self.folder_of_the_watchers(),
        ] {
            if let Ok(locks) = fs::read_dir(folder) {
                for lock in locks.flatten() {
                    let mut left = processes_with_the_file(&lock.path());
                    left.retain(|process| *process != process::id().to_string());
                    end_what_is_left_of(&left);
                }
            }
        }
    }
}
