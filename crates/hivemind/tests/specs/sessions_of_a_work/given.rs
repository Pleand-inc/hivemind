#![cfg(test)]

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::process::Command;

use tempfile::TempDir;

use super::run::{
    ARGUMENTS_OF_A_RUN, HOME_OF_THE_RUN, PATH, at_the_home_of, computer_whose_agent_is,
    computer_with, ended, home_of_the_run, program_of_the_tests, run_on, started,
};
use crate::agent::TestAgent;
use crate::computer::PROGRAM;
use crate::processes::{kill, numbers_of_the_open_files_of};
use crate::work::{ANOTHER_WORK, KEY, W};

const ID_WITHOUT_A_RECORD: &str = "c1d8a6f2-3b57-4e90-9c44-0fa27be6135d";
const CLOSE_THE_FILES_OF_OTHER_TESTS: &str =
    r#"for file in {3..254}; do eval "exec $file>&-"; done; exec "$0" "$@""#;
const PUT_THERE_BY_MACOS: &str = "__CF_USER_TEXT_ENCODING";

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
    fs::write(
        home_of_the_run().join("environment"),
        listed(env::vars_os()),
    )
    .unwrap();
}

#[test]
fn the_variables_of_a_run() {
    let projects = TempDir::new().unwrap();
    let computer = computer_whose_agent_is(
        &[
            program_of_the_tests().to_str().unwrap(),
            "--ignored",
            "--exact",
            "sessions_of_a_work::given::an_agent_that_tells_its_environment",
        ],
        projects.path(),
    );
    let home = computer.home().to_str().unwrap();
    let variables = [
        ("HOME", home),
        ("PATH", PATH),
        (HOME_OF_THE_RUN, home),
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

    let mut run = run_on(&computer);
    run.envs(variables);
    let ran = ended(&computer, started(&computer, &mut run));

    assert_eq!(ran.outcome, "session-started");
    assert_eq!(
        fs::read_to_string(computer.home().join("environment")).unwrap(),
        listed(variables.map(of_text))
    );
}

#[test]
fn the_umask_of_a_run() {
    for umask in ["0027", "0002"] {
        let agent = TestAgent::that_runs("umask | tell umask");
        let computer = computer_with(&agent);
        let mut shell = Command::new("/bin/sh");
        shell
            .args(["-c", &format!(r#"umask {umask} && exec "$0" "$@""#)])
            .arg(program_of_the_tests())
            .args(ARGUMENTS_OF_A_RUN);

        let run = started(&computer, &mut at_the_home_of(&computer, shell));

        assert_eq!(ended(&computer, run).outcome, "session-started");
        assert_eq!(agent.told("umask").trim(), umask);
    }
}

#[test]
fn what_the_agent_gets() {
    let agent = TestAgent::that_runs(&format!(
        r#"
printf '%s\n' "$@" | tell arguments
env | tell environment
for id in {W} {ID_WITHOUT_A_RECORD} {ANOTHER_WORK}; do '{PROGRAM}' work show $id; done 2>&1 | tell shown
echo $$ | tell process
exec sleep 20"#
    ));
    let computer = computer_with(&agent);
    computer.took(W, "Move the button to the left");
    fs::write(computer.record_file(ANOTHER_WORK), "{").unwrap();

    let mut without_files_of_other_tests = Command::new("/bin/bash");
    without_files_of_other_tests
        .args(["-c", CLOSE_THE_FILES_OF_OTHER_TESTS])
        .arg(program_of_the_tests())
        .args(ARGUMENTS_OF_A_RUN);
    let run = started(
        &computer,
        &mut at_the_home_of(&computer, without_files_of_other_tests),
    );
    let process = agent.process("process");
    let open_files = numbers_of_the_open_files_of(&process);
    kill(&process);
    let ran = ended(&computer, run);

    assert_eq!(open_files, [0, 1, 2]);
    assert!(agent.told("shown").contains("Move the button to the left"));
    assert!(agent.told("shown").contains(ID_WITHOUT_A_RECORD));
    assert!(agent.told("shown").contains(ANOTHER_WORK));
    for told in ["arguments", "environment", "shown"] {
        assert!(!agent.told(told).contains(KEY), "{told}");
    }
    assert!(!ran.errors.contains(KEY));
}
