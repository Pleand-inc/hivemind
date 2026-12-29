#![cfg(test)]

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::Command;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::processes::{kill, numbers_of_the_open_files_of};
use crate::runs::{computer_of, ran_with, run_through_a_shell, start};
use crate::server::{Reply, TestServer, Then, answer};
use crate::work::{ANSWER_WITH_W, W};

const WITH_TWO_OPEN_FILES: &str =
    r#"exec 9<"$HOME/.hivemind/key" 200>"$HOME/pipe"; exec "$0" "$@""#;

pub fn texts_under(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                texts_under(&path)
            } else {
                vec![fs::read_to_string(&path).unwrap()]
            }
        })
        .collect()
}

#[test]
fn a_run_that_was_started_with_an_open_file() {
    let agent = TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT);
    let end_was_seen = agent.folder().join("end-was-seen");
    let server = TestServer::with(vec![
        Reply {
            at_once: Vec::new(),
            then: Then::OnceThereIs(end_was_seen.clone(), answer(200, ANSWER_WITH_W)),
        },
        Reply::taken(),
    ]);
    let computer = computer_of(&server, &agent);
    let pipe = computer.home().join("pipe");
    assert!(
        Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap()
            .success()
    );

    let mut run = start(&mut run_through_a_shell(&computer, WITH_TWO_OPEN_FILES));
    let read = File::open(&pipe).unwrap().read(&mut [0; 1]).unwrap();

    assert_eq!(read, 0);
    assert!(run.still_runs());
    fs::write(end_was_seen, "").unwrap();
    let process = agent.process("process");
    let open_files = numbers_of_the_open_files_of(&process);
    kill(&process);
    run.ended();
    assert_eq!(open_files, [0, 1, 2]);
}

#[test]
fn a_run_without_a_standard_error() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after("echo 'no login' >&2");
    let computer = computer_of(&server, &agent);

    let ran = ran_with(&mut run_through_a_shell(
        &computer,
        r#"exec "$0" "$@" 2>&-"#,
    ));

    assert_eq!(ran.status, Some(0));
    let kept = texts_under(&computer.folder()).concat();
    assert!(kept.contains("Move the button to the left"));
    assert_eq!(computer.record_of(W).session.unwrap().id, "7c5dcf5d");
    assert!(!kept.contains("session 7c5dcf5d"));
    assert!(!kept.contains("no login"));
}
