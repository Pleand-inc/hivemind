#![cfg(test)]

use std::fs::File;
use std::io::Read;
use std::process::Command;
use std::sync::mpsc::channel;
use std::thread;

use nix::unistd::{Pid, getsid};

use crate::companions::{OpenSession, variables_of_a_hook};
use crate::computer::PROGRAM;
use crate::processes::{
    LONGEST_WAIT, folder_of, is_running, names_of_the_open_files_of, processes_with_the_file,
    terminal_of, variables_of, wait_until,
};
use crate::runs::SHELL_THAT_OPENS_FILES_BEYOND_9;
use crate::server::ASKED_FOR_A_WORK;
use crate::session::Session;
use crate::watching_a_session::outlives::a_terminal_that_runs;

const NOTHING: &str = "/dev/null";
const WITH_AN_OPEN_FILE_BEYOND_9: &str = r#"exec 200>"$HOME/pipe"; exec "$0" "$@""#;

#[test]
fn what_the_companion_has() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let open = OpenSession::new();
    let pipe = computer.home().join("pipe");
    assert!(
        Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap()
            .success()
    );
    let variables = variables_of_a_hook(&open.process)
        .map(|(name, value)| format!("{name}={value}"))
        .join(" ");
    let hook = format!(
        "export MARK=7 {variables}; exec {SHELL_THAT_OPENS_FILES_BEYOND_9} -c '{WITH_AN_OPEN_FILE_BEYOND_9}' '{PROGRAM}' hook run"
    );

    let mut terminal = a_terminal_that_runs(&hook, computer);
    let (reader, end_of_the_pipe) = channel();
    thread::spawn(move || {
        File::open(&pipe)
            .unwrap()
            .read_to_end(&mut Vec::new())
            .unwrap();
        reader.send(()).unwrap();
    });
    let status_of_the_hook = terminal.wait().unwrap().code();
    assert_eq!(status_of_the_hook, Some(0));
    end_of_the_pipe.recv_timeout(LONGEST_WAIT).unwrap();

    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
    let lock = computer.lock_of_the_companion_of(&open.process);
    let companion = processes_with_the_file(&lock).concat();
    assert!(is_running(&companion));
    let of_a_pause = |files: &[String]| {
        files.len() == 4
            && files[..3] == [NOTHING; 3]
            && files[3].ends_with(lock.file_name().unwrap().to_str().unwrap())
    };
    wait_until("a pause with the lock as its one other open file", || {
        of_a_pause(&names_of_the_open_files_of(&companion))
    });
    let number = Pid::from_raw(companion.parse().unwrap());
    assert_eq!(getsid(Some(number)), Ok(number));
    assert_eq!(folder_of(&companion), "/");
    let terminal = terminal_of(&companion);
    assert!(terminal.starts_with('?'), "{terminal}");
    let variables = variables_of(&companion);
    for variable in [
        "EMPTY=",
        "MARK=7",
        &format!("HOME={}", computer.home().display()),
    ] {
        assert!(
            variables.contains(&variable.to_owned()),
            "{variable}: {variables:?}"
        );
    }
}
