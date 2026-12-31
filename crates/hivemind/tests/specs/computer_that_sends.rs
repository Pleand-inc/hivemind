#![cfg(test)]

use std::fs;
use std::io::Read;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hivemind::address::Address;
use hivemind::check_on_another_computer::{CheckToSend, End, Failure};
use hivemind::ending_signals::EndingSignal;
use hivemind::identifier::Identifier;
use hivemind::key;
use hivemind::requests::Server;
use hivemind::sent_check::SentCheck;
use hivemind::watch::Clock;
use serde::Deserialize;

use crate::computer::{Computer, PROGRAM};
use crate::computer_with_checks::{Checkout, ComputerWithChecks, check_of, git};
use crate::runs::{Ran, in_the_environment_of_a_test, ran_with};
use crate::server_of_checks::{self, Answer, C, SentPart, ServerOfChecks};
use crate::work::KEY;

pub const ADDRESS_OF_THE_REMOTE: &str = "git@forge.example:acme/engine.git";
pub const WORDS: [&str; 5] = ["--organization", "Acme", "--", "make", "test"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub path: String,
    pub commit: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SentBody {
    pub repository: String,
    pub command: Vec<String>,
    pub parts: Vec<Part>,
    pub bundle: Option<String>,
    pub ends_after_seconds: u64,
}

pub struct ComputerThatSends {
    pub with_checks: ComputerWithChecks,
    pub remote: PathBuf,
}

pub struct Waited {
    pub end: Result<End, Failure>,
    pub said: Vec<String>,
    pub pauses: Vec<Duration>,
}

pub struct SilentRemote(TcpListener);

pub fn answer_with_the_check(state: &str) -> Answer {
    Answer::of(200, &format!(r#"{{"check":{{"id":"{C}",{state}}}}}"#))
}

pub fn taken() -> Answer {
    Answer::of(
        201,
        &format!(r#"{{"check":{{"id":"{C}","state":"waiting"}}}}"#),
    )
}

pub fn waiting() -> Answer {
    answer_with_the_check(
        r#""state":"waiting","computer":null,"person":null,"exitStatus":null,"reason":null,"output":null"#,
    )
}

pub fn running_on(computer: &str) -> Answer {
    let computer = serde_json::to_string(computer).unwrap();
    answer_with_the_check(&format!(
        r#""state":"running","computer":{computer},"person":"{C}","exitStatus":null,"reason":null,"output":null"#
    ))
}

pub fn ended_with(exit_status: &str, output: &str) -> Answer {
    let output = serde_json::to_string(output).unwrap();
    answer_with_the_check(&format!(
        r#""state":"ended","computer":"studio","person":"{C}","exitStatus":{exit_status},"reason":null,"output":{output}"#
    ))
}

pub fn refusal(status: u16, error: &str) -> Answer {
    Answer::of(status, &format!(r#"{{"error":{{{error}}}}}"#))
}

pub fn give_a_remote(checkout: &Checkout, remote: &Path, address: &str) {
    let folder = remote.to_str().unwrap();
    git(&checkout.0, &["clone", "--quiet", "--bare", ".", folder]);
    let rewritten = format!("url.{folder}.insteadOf");
    git(&checkout.0, &["config", &rewritten, address]);
    git(&checkout.0, &["remote", "add", "origin", address]);
    git(&checkout.0, &["fetch", "--quiet", "origin"]);
}

pub fn waited_for_the_end(server: &ServerOfChecks) -> Waited {
    let computer = Computer::with_the_key(KEY);
    let mut check = CheckToSend {
        check: SentCheck::of(
            &Identifier::of(C).unwrap(),
            Server::at(
                Address::of(&server.address()).unwrap(),
                key::of_this_computer(&computer.own()).unwrap(),
            ),
        ),
        organization: "Acme".to_owned(),
        body: "{}".to_owned(),
    };
    let began = Instant::now();
    let (sender, pauses) = channel();
    let clock = Clock {
        now: || {
            let gone: Vec<Duration> = pauses.try_iter().collect();
            for time in &gone {
                sender.send(*time).unwrap();
            }
            began + gone.iter().sum::<Duration>()
        },
        pause: |time| -> Option<EndingSignal> {
            sender.send(time).unwrap();
            None
        },
    };
    let mut said = Vec::new();
    let end = check.end(&clock, &mut |line| said.push(line.to_owned()));
    Waited {
        end,
        said,
        pauses: pauses.try_iter().collect(),
    }
}

impl SentBody {
    pub fn commit(&self) -> &str {
        &self.parts.first().unwrap().commit
    }

    pub fn paths(&self) -> Vec<&str> {
        self.parts.iter().map(|part| part.path.as_str()).collect()
    }

    pub fn bytes_of_the_bundle(&self) -> Vec<u8> {
        STANDARD.decode(self.bundle.as_ref().unwrap()).unwrap()
    }

    pub fn commits_that_the_bundle_needs(&self) -> Vec<String> {
        String::from_utf8_lossy(&self.bytes_of_the_bundle())
            .lines()
            .take_while(|line| !line.is_empty())
            .filter_map(|line| line.strip_prefix('-')?.split(' ').next())
            .map(str::to_owned)
            .collect()
    }

    pub fn output_on(&self, another: &ComputerWithChecks, script: &str) -> String {
        another.output_of_the_check(server_of_checks::SentCheck {
            parts: self
                .parts
                .iter()
                .map(|part| SentPart {
                    path: part.path.clone(),
                    commit: part.commit.clone(),
                })
                .collect(),
            bundle: self.bundle.clone(),
            ..check_of(&[], script)
        })
    }
}

impl ComputerThatSends {
    pub fn whose_checkout_is_made_by(make: impl FnOnce(PathBuf) -> Checkout) -> Self {
        let with_checks = ComputerWithChecks::whose_checkout_is_made_by(make);
        let home = with_checks.computer.home();
        fs::create_dir(home.join("temporary")).unwrap();
        let remote = home.join("remotes/engine.git");
        Self {
            with_checks,
            remote,
        }
    }

    pub fn new() -> Self {
        let this = Self::whose_checkout_is_made_by(Checkout::at);
        give_a_remote(this.checkout(), &this.remote, ADDRESS_OF_THE_REMOTE);
        this
    }

    pub fn home(&self) -> &Path {
        self.with_checks.computer.home()
    }

    pub const fn checkout(&self) -> &Checkout {
        &self.with_checks.checkout
    }

    pub fn push(&self, branch: &str) {
        let to = format!("HEAD:refs/heads/{branch}");
        git(&self.checkout().0, &["push", "--quiet", "origin", &to]);
    }

    pub fn has_the_server(&self, server: &ServerOfChecks) {
        self.with_checks.has_the_settings(&server.address(), "");
    }

    pub fn run_in(&self, folder: &Path, words: &[&str]) -> Command {
        let mut command = Command::new(PROGRAM);
        command.args(["check", "run"]).args(words);
        let mut command = in_the_environment_of_a_test(&self.with_checks.computer, command);
        command
            .current_dir(folder)
            .env("TMPDIR", self.home().join("temporary"));
        command
    }

    pub fn run(&self) -> Command {
        self.run_in(&self.checkout().0, &WORDS)
    }

    pub fn ran_with(&self, answers: Vec<Answer>) -> Ran {
        let server = ServerOfChecks::that_answers(Vec::new(), answers);
        self.has_the_server(&server);
        ran_with(&mut self.run())
    }

    pub fn line_and_body_sent_by(&self, command: &mut Command) -> (String, SentBody) {
        let refusal = refusal(409, r#""code":"no-computer""#);
        let server = ServerOfChecks::that_answers(Vec::new(), vec![refusal]);
        self.has_the_server(&server);
        let ran = ran_with(command);
        assert_eq!(ran.status, Some(75), "{}", ran.errors());
        let said = server.next();
        assert_eq!(server.heard_until_now().len(), 0);
        (said.line, serde_json::from_str(&said.text).unwrap())
    }

    pub fn body_sent(&self) -> SentBody {
        self.line_and_body_sent_by(&mut self.run()).1
    }

    pub fn another_computer_without_submodules(&self) -> ComputerWithChecks {
        ComputerWithChecks::whose_checkout_is_made_by(|folder| {
            Checkout::cloned_from(&Checkout(self.remote.clone()), folder)
        })
    }

    pub fn another_computer(&self) -> ComputerWithChecks {
        let another = self.another_computer_without_submodules();
        git(
            &another.checkout.0,
            &["submodule", "--quiet", "update", "--init", "--recursive"],
        );
        another
    }

    pub fn clone_that_took(&self, body: &SentBody) -> Checkout {
        let taken = Checkout::cloned_from(
            &Checkout(self.remote.clone()),
            self.home().join("clone-that-took"),
        );
        let file = self.home().join("sent.bundle");
        fs::write(&file, body.bytes_of_the_bundle()).unwrap();
        let file = file.to_str().unwrap();
        git(&taken.0, &["fetch", "--quiet", file, "+refs/*:refs/sent/*"]);
        taken
    }

    pub fn assert_that_nothing_temporary_is_left(&self) {
        let left = fs::read_dir(self.home().join("temporary")).unwrap().count();
        assert_eq!(left, 0);
    }
}

impl SilentRemote {
    pub fn new() -> Self {
        Self(TcpListener::bind("127.0.0.1:0").unwrap())
    }

    pub fn is_the_remote_of(&self, checkout: &Checkout) {
        let port = self.0.local_addr().unwrap().port();
        let address = format!("git://127.0.0.1:{port}/engine.git");
        git(
            &checkout.0,
            &["config", "remote.origin.url", address.as_str()],
        );
    }

    pub fn hears_until_the_other_side_is_gone(&self, then: impl FnOnce()) {
        let (mut stream, _) = self.0.accept().unwrap();
        stream.read_exact(&mut [0; 1]).unwrap();
        then();
        stream.read_to_end(&mut Vec::new()).unwrap();
    }
}
