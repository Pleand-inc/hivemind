#![cfg(test)]

mod left_behind;
mod printed;
mod settings;
mod words;

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use crate::computer::{Computer, PROGRAM};
use crate::runs::{Ran, in_the_environment_of_a_test, ran_with};
use crate::server::{Reply, TestServer};
use crate::session_on_the_record::{SessionOnTheRecord, assert_done};

pub const C: &str = "4d6973513ea24139ac4da7ba700989d3d0a00ffc";
pub const DEVELOP: [&str; 2] = ["ada/engine", "develop"];

pub fn with_the_commit(commit: &str) -> Reply {
    Reply::of(200, &format!(r#"{{"commit":"{commit}"}}"#))
}

pub fn showing_with(hivemind: &Path, computer: &Computer, words: &[impl AsRef<OsStr>]) -> Command {
    let mut command = Command::new(hivemind);
    command.args(["branch", "show"]).args(words);
    in_the_environment_of_a_test(computer, command)
}

pub fn showing(computer: &Computer, words: &[impl AsRef<OsStr>]) -> Command {
    showing_with(Path::new(PROGRAM), computer, words)
}

pub fn shown_on(computer: &Computer) -> Ran {
    ran_with(&mut showing(computer, &DEVELOP))
}

pub fn computer_that_reaches(replies: Vec<Reply>) -> (Computer, TestServer) {
    let SessionOnTheRecord { server, computer } = SessionOnTheRecord::with(replies);
    (computer, server)
}

pub fn assert_prints(commit: &str, ran: &Ran) {
    assert_done(ran);
    assert_eq!(ran.output, format!("{commit}\n"));
}
