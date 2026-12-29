#![cfg(test)]

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::agent::TestAgent;
use crate::computer::{Computer, PROGRAM};
use crate::processes::{
    folder_of, is_running, names_of_the_open_files_of, terminal_of, variables_of, wait_until,
};
use crate::runs::{computer_of, run_on, shell_on, start};
use crate::server::{TestServer, heartbeat_of};
use crate::work::{KEY, W};

const TIME_OF_A_HEARTBEAT: Duration = Duration::from_secs(75);

pub fn a_terminal_that_runs(script: &str, computer: &Computer) -> Child {
    let script_of_the_terminal = if cfg!(target_os = "macos") {
        r#"exec script -q /dev/null /bin/sh -c "$SCRIPT""#
    } else {
        r#"exec script -qec "$SCRIPT" /dev/null"#
    };
    shell_on(computer, script_of_the_terminal)
        .env("SCRIPT", script)
        .env("SHELL", "/bin/sh")
        .env("EMPTY", "")
        .env("CLAUDE_CONFIG_DIR", "/srv/claude")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

fn agent_whose_session_is_not_below_the_run() -> TestAgent {
    let agent = TestAgent::that_runs("echo 'session 7c5dcf5d'");
    agent.leaves_a_session();
    agent
}

#[test]
fn the_terminal_is_closed() {
    let server = TestServer::that_gives_w();
    let agent = agent_whose_session_is_not_below_the_run();
    let computer = computer_of(&server, &agent);
    let left = agent.folder().join("left");
    let mut terminal = a_terminal_that_runs(
        &format!(
            r#"tty > "$HOME/terminal"; "{PROGRAM}" work take; echo $? > "$HOME/ended"; echo $$ > "{0}.new"; mv "{0}.new" "{0}"; exec sleep 60"#,
            left.display()
        ),
        &computer,
    );
    let left_at_the_terminal = agent.process("left");
    let watcher = computer.watcher_of(W);
    let of_the_terminal = terminal_of(&left_at_the_terminal);
    let of_the_watcher = terminal_of(&watcher);
    let folder = folder_of(&watcher);
    let mut open_files = names_of_the_open_files_of(&watcher);
    let variables = variables_of(&watcher);

    terminal.kill().unwrap();
    terminal.wait().unwrap();
    wait_until("the end of what was left at the terminal", || {
        !is_running(&left_at_the_terminal)
    });
    server.arrivals_since_the_last_look();

    server.arrivals_until(&heartbeat_of(W), TIME_OF_A_HEARTBEAT);
    assert!(is_running(&watcher));
    assert!(!of_the_terminal.starts_with('?'), "{of_the_terminal}");
    assert!(of_the_watcher.starts_with('?'), "{of_the_watcher}");
    assert_eq!(folder, "/");
    let lock = open_files.pop().unwrap();
    assert!(Path::new(&lock).ends_with(format!(".hivemind/sessions/{W}.lock")));
    assert_eq!(open_files, ["/dev/null"; 3]);
    for variable in [
        "EMPTY=",
        "CLAUDE_CONFIG_DIR=/srv/claude",
        &format!("HOME={}", computer.home().display()),
    ] {
        assert!(
            variables.contains(&variable.to_owned()),
            "{variable}: {variables:?}"
        );
    }
    assert!(!variables.concat().contains(KEY), "{variables:?}");
}

#[test]
fn the_process_group_of_the_run_gets_signals() {
    let server = TestServer::that_gives_w();
    let agent = agent_whose_session_is_not_below_the_run();
    let computer = computer_of(&server, &agent);
    let run = start(run_on(&computer).process_group(0));
    let group = format!("-{}", run.process());
    assert_eq!(run.ended().status, Some(0));

    for signal in ["-1", "-2", "-15"] {
        Command::new("kill")
            .args([signal, "--", &group])
            .stderr(Stdio::null())
            .status()
            .unwrap();
    }

    server.arrivals_until(&heartbeat_of(W), TIME_OF_A_HEARTBEAT);
}

#[test]
fn the_program_that_started_the_run_waits_for_its_outputs() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let mut run = run_on(&computer)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = run.stdout.take().unwrap();
    let mut errors = run.stderr.take().unwrap();

    assert_eq!(run.wait().unwrap().code(), Some(0));
    let end = Instant::now();
    output.read_to_string(&mut String::new()).unwrap();
    errors.read_to_string(&mut String::new()).unwrap();

    assert!(
        end.elapsed() < Duration::from_secs(2),
        "{:?}",
        end.elapsed()
    );
    assert!(is_running(&computer.watcher_of(W)));
}
