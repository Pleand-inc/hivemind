#![cfg(test)]

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process;

use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::computer::PROGRAM;
use crate::processes::{children_of, kill, numbers_of_the_open_files_of, sockets_of};
use crate::runs::{
    PATH, computer_of, computer_whose_agent_is, ran_with, run_on, run_through_a_shell, start,
    work_command_on,
};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, told_a_session_of};
use crate::session::{Session, each_command_with_its_step};
use crate::work::{ANOTHER_WORK, KEY, W};

const ID_WITHOUT_A_RECORD: &str = "c1d8a6f2-3b57-4e90-9c44-0fa27be6135d";
pub const PUT_THERE_BY_MACOS: &str = "__CF_USER_TEXT_ENCODING";

fn listed(variables: impl IntoIterator<Item = (OsString, OsString)>) -> String {
    let sorted: BTreeMap<_, _> = variables
        .into_iter()
        .filter(|(name, _)| name != PUT_THERE_BY_MACOS)
        .collect();
    format!("{sorted:#?}")
}

fn of_text((name, value): (&str, &str)) -> (OsString, OsString) {
    (name.into(), value.into())
}

#[test]
#[ignore = "a test starts it as the agent"]
fn an_agent_that_tells_its_environment() {
    let home = PathBuf::from(env::var_os("HOME").unwrap());
    fs::write(home.join("environment"), listed(env::vars_os())).unwrap();
    println!("session 7c5dcf5d");
}

#[test]
fn the_variables_of_a_run() {
    let server = TestServer::that_gives_w();
    let projects = TempDir::new().unwrap();
    let agent = TestAgent::that_starts_a_session();
    agent.lists("7c5dcf5d", process::id());
    let computer = computer_whose_agent_is(
        &[
            env::current_exe().unwrap().to_str().unwrap(),
            "--ignored",
            "--nocapture",
            "--exact",
            "sessions_of_a_work::given::an_agent_that_tells_its_environment",
        ],
        &server,
        projects.path(),
    )
    .whose_list_is(&agent.program_of_the_list());
    let variables = [
        ("HOME", computer.home().to_str().unwrap()),
        ("PATH", PATH),
        ("ALL_PROXY", "http://127.0.0.1:1"),
        ("HTTPS_PROXY", "http://127.0.0.1:2"),
        ("HTTP_PROXY", "http://127.0.0.1:3"),
        ("NO_PROXY", "a.example"),
        ("all_proxy", "http://127.0.0.1:4"),
        ("https_proxy", "http://127.0.0.1:5"),
        ("http_proxy", "http://127.0.0.1:6"),
        ("no_proxy", "b.example"),
        ("EMPTY", ""),
        ("TWO_LINES", "a\nb"),
        ("MY_KEY", KEY),
    ];

    let ran = ran_with(run_on(&computer).envs(variables));

    assert_eq!(ran.status, Some(0));
    assert_eq!(
        fs::read_to_string(computer.home().join("environment")).unwrap(),
        listed(variables.map(of_text))
    );
}

#[test]
fn the_umask_of_a_run() {
    for umask in ["0027", "0002"] {
        let server = TestServer::that_gives_w();
        let agent = TestAgent::that_starts_a_session_after("umask | tell umask");
        let computer = computer_of(&server, &agent);

        let ran = ran_with(&mut run_through_a_shell(
            &computer,
            &format!(r#"umask {umask} && exec "$0" "$@""#),
        ));

        assert_eq!(ran.status, Some(0));
        assert_eq!(agent.told("umask").trim(), umask);
    }
}

#[test]
fn what_the_agent_gets() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(&format!(
        r#"
printf '%s\n' "$@" | tell arguments
env | tell environment
printf '{{' > "$HOME/.hivemind/works/{ANOTHER_WORK}.json"
for id in {W} {ID_WITHOUT_A_RECORD} {ANOTHER_WORK}; do '{PROGRAM}' work show $id; done 2>&1 | tell shown
echo $$ | tell process
exec sleep 20"#
    ));
    let computer = computer_of(&server, &agent);

    let run = start(&mut run_on(&computer));
    let process = agent.process("process");
    let open_files = numbers_of_the_open_files_of(&process);
    kill(&process);
    let ran = run.ended();

    assert_eq!(open_files, [0, 1, 2]);
    assert!(agent.told("shown").contains("Move the button to the left"));
    assert!(agent.told("shown").contains(ID_WITHOUT_A_RECORD));
    assert!(agent.told("shown").contains(ANOTHER_WORK));
    for told in ["arguments", "environment", "shown"] {
        assert!(!agent.told(told).contains(KEY), "{told}");
    }
    assert!(!ran.errors().contains(KEY));
}

#[test]
fn no_other_program_sends_the_requests() {
    let step = told_a_session_of(W);
    for (replies, waits_for) in [
        (vec![Reply::silence()], ASKED_FOR_A_WORK),
        (vec![Reply::with_w(), Reply::silence()], step.as_str()),
    ] {
        let server = TestServer::with(replies);
        let agent = TestAgent::that_starts_a_session();
        let computer = computer_of(&server, &agent);
        let mut run = start(&mut run_on(&computer));
        while server.next_arrival() != waits_for {}

        let children = children_of(run.process());

        assert!(run.still_runs());
        run.killed();
        let watchers = computer.watchers_of(W);
        assert_eq!(children, watchers.concat(), "{waits_for}");
        for watcher in watchers {
            assert_eq!(sockets_of(watcher), "", "{waits_for}");
        }
    }
}

#[test]
fn no_other_program_sends_the_request_of_a_command() {
    let session = Session::with(vec![Reply::silence()]);
    let mut command = start(&mut work_command_on(&session.computer, &["complete", W]));
    session.server.next_arrival();

    let children = children_of(command.process());

    assert!(command.still_runs());
    command.killed();
    assert_eq!(children, "");
}

#[test]
fn what_the_commands_of_the_steps_print() {
    for (command, _) in each_command_with_its_step() {
        for session in [
            Session::with(vec![Reply::taken()]),
            Session::with(vec![Reply::of(401, KEY)]),
            Session::with(vec![Reply::of(409, KEY)]),
            Session::that_reaches_no_server(),
        ] {
            let ran = session.runs(&command);

            assert!(!ran.output.contains(KEY), "{}", ran.output);
            assert!(!ran.errors().contains(KEY), "{}", ran.errors());
        }
    }
}
