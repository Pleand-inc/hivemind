#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
#[cfg(target_os = "linux")]
use hivemind::process_on_linux::processes_of_the_place;
#[cfg(target_os = "macos")]
use hivemind::process_on_macos::processes_of_the_place;
use serde::{Deserialize, Serialize};

use crate::computer::{Computer, PROGRAM};
use crate::processes::wait_until;
use crate::runs::{Ran, computer_with, in_the_environment_of_a_test, ran_with};
use crate::server_of_checks::{C, O, SentCheck, SentPart, ServerOfChecks};

pub const SECRET: &str = "d41c-of-the-person";

pub struct Checkout(pub PathBuf);

pub struct ComputerWithChecks {
    pub computer: Computer,
    pub checkout: Checkout,
}

#[derive(Clone, Serialize)]
pub struct Entry {
    pub organization: String,
    pub repository: String,
    pub folder: PathBuf,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reads: Vec<PathBuf>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct KeptRound {
    pub at: u64,
    pub pause: u64,
    pub met: String,
}

pub fn git(folder: &Path, words: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["-c", "protocol.file.allow=always"])
        .args(words)
        .envs([
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_AUTHOR_NAME", "Ada"),
            ("GIT_AUTHOR_EMAIL", "ada@example.com"),
            ("GIT_COMMITTER_NAME", "Ada"),
            ("GIT_COMMITTER_EMAIL", "ada@example.com"),
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{words:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

impl Checkout {
    pub fn at(folder: PathBuf) -> Self {
        Self::with_the_format("sha1", folder)
    }

    pub fn with_the_format(format: &str, folder: PathBuf) -> Self {
        fs::create_dir_all(&folder).unwrap();
        let format = format!("--object-format={format}");
        git(
            &folder,
            &["init", "--quiet", "--initial-branch=main", &format],
        );
        let checkout = Self(folder);
        checkout.commits("file", "one\n");
        checkout
    }

    pub fn cloned_from(other: &Self, folder: PathBuf) -> Self {
        let (from, to) = (other.0.to_str().unwrap(), folder.to_str().unwrap());
        git(Path::new("/"), &["clone", "--quiet", from, to]);
        Self(folder)
    }

    pub fn writes(&self, file: &str, text: &str) {
        fs::write(self.0.join(file), text).unwrap();
    }

    pub fn commits(&self, file: &str, text: &str) -> String {
        self.writes(file, text);
        self.commits_what_is_there()
    }

    pub fn commits_what_is_there(&self) -> String {
        git(&self.0, &["add", "--all"]);
        git(&self.0, &["commit", "--quiet", "--message", "a change"]);
        self.commit()
    }

    pub fn commit(&self) -> String {
        git(&self.0, &["rev-parse", "HEAD"])
    }

    pub fn has(&self, commit: &str) -> bool {
        Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args(["cat-file", "-e", commit])
            .output()
            .unwrap()
            .status
            .success()
    }

    pub fn bundle_of_what_came_after(&self, before: &str) -> String {
        let file = self.0.with_extension("bundle");
        let name = file.to_str().unwrap();
        git(
            &self.0,
            &["bundle", "create", "--quiet", name, "main", "--not", before],
        );
        STANDARD.encode(fs::read(file).unwrap())
    }
}

pub fn check_of(parts: &[(&str, &str)], script: &str) -> SentCheck {
    SentCheck {
        id: C.to_owned(),
        kind: "check".to_owned(),
        held_for_seconds: 60,
        organization: O.to_owned(),
        repository: "engine".to_owned(),
        command: ["sh", "-c", script].map(str::to_owned).to_vec(),
        parts: parts
            .iter()
            .map(|(path, commit)| SentPart {
                path: (*path).to_owned(),
                commit: (*commit).to_owned(),
            })
            .collect(),
        bundle: None,
        ends_after_seconds: 60,
    }
}

pub fn returned(reason: &str) -> String {
    format!(r#"{{"state":"returned","reason":"{reason}"}}"#)
}

impl ComputerWithChecks {
    pub fn whose_checkout_is_made_by(make: impl FnOnce(PathBuf) -> Checkout) -> Self {
        let computer = computer_with("{}");
        let checkout = make(computer.home().join("engine"));
        fs::write(computer.home().join("secret"), SECRET).unwrap();
        Self { computer, checkout }
    }

    pub fn new() -> Self {
        Self::whose_checkout_is_made_by(Checkout::at)
    }

    pub fn has_the_settings(&self, server: &str, further: &str) {
        let settings = format!(
            r#"{{"server":"{server}","folder":{:?},"take":false,"load":1000,"signs":false{further}}}"#,
            self.computer.home()
        );
        fs::write(self.computer.settings_file(), settings).unwrap();
    }

    pub fn takes_checks_as(&self, entries: &[Entry], server: &ServerOfChecks) {
        let entries = serde_json::to_string(entries).unwrap();
        self.has_the_settings(&server.address(), &format!(r#","checks":{entries}"#));
    }

    pub fn entry(&self, repository: &str) -> Entry {
        Entry {
            organization: O.to_owned(),
            repository: repository.to_owned(),
            folder: self.checkout.0.clone(),
            reads: Vec::new(),
        }
    }

    pub fn takes_checks_that_read(&self, reads: &[&Path], server: &ServerOfChecks) {
        let entry = Entry {
            reads: reads.iter().map(|path| (*path).to_owned()).collect(),
            ..self.entry("engine")
        };
        self.takes_checks_as(&[entry], server);
    }

    pub fn takes_checks_of(&self, server: &ServerOfChecks) {
        self.takes_checks_that_read(&[], server);
    }

    pub fn run(&self) -> Command {
        let mut command = Command::new(PROGRAM);
        command.args(["check", "take"]);
        in_the_environment_of_a_test(&self.computer, command)
    }

    pub fn takes_a_check(&self) -> Ran {
        ran_with(&mut self.run())
    }

    pub fn check_with(&self, script: &str) -> SentCheck {
        check_of(&[(".", &self.checkout.commit())], script)
    }

    pub fn end_of(&self, check: SentCheck) -> String {
        let server = ServerOfChecks::with(&[check]);
        self.takes_checks_of(&server);
        let ran = self.takes_a_check();
        assert_eq!(ran.status, Some(0), "{}", ran.errors());
        server.next_end().text
    }

    pub fn output_of_the_check(&self, check: SentCheck) -> String {
        let server = ServerOfChecks::with(&[check]);
        self.takes_checks_of(&server);
        let ran = self.takes_a_check();
        assert_eq!(ran.status, Some(0), "{}", ran.errors());
        let end = server.next_end();
        assert_eq!(end.state().unwrap(), "ended", "{}", end.text);
        end.output()
    }

    pub fn output_of(&self, script: &str) -> String {
        self.output_of_the_check(self.check_with(script))
    }

    pub fn folder_of_the_checks(&self) -> PathBuf {
        self.computer.folder().join("checks")
    }

    pub fn folder_of_c(&self) -> PathBuf {
        self.folder_of_the_checks().join(C)
    }

    pub fn processes_of_c(&self) -> Vec<i32> {
        fs::canonicalize(self.folder_of_the_checks()).map_or_else(
            |_| Vec::new(),
            |checks| processes_of_the_place(&checks.join(C)),
        )
    }

    pub fn waits_until_c_has_written(&self, file: &str) {
        let file = self.folder_of_c().join("code").join(file);
        wait_until("the file of the check", || file.exists());
    }

    pub fn assert_that_nothing_of_c_is_left(&self) {
        assert_eq!(self.processes_of_c(), [0; 0]);
        assert!(!self.folder_of_c().exists());
    }

    pub fn last_round_of_the_checks(&self) -> KeptRound {
        let round = fs::read(self.folder_of_the_checks().join("round.json")).unwrap();
        serde_json::from_slice(&round).unwrap()
    }
}
