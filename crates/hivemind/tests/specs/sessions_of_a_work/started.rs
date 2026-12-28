#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;

use hivemind::agent::text_of_the_start;
use tempfile::TempDir;

use super::run::{
    ARGUMENTS_OF_A_RUN, PATH, at_the_home_of, computer_whose_agent_is, computer_with, ended,
    program_of_the_tests, ran, run_on, started,
};
use crate::agent::{TestAgent, copy_a_program};
use crate::computer::{Computer, PROGRAM};
use crate::work::{W, w};

const TEXT: &str = "hivemind started this session, and nobody sits at the keyboard. It is for the work 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11, which a person handed over on the web. Read what the work asks with this command: '/usr/local/bin/hivemind' work show 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. Do the work as far as opening a pull request, and do not merge it.";

fn text_with(hivemind: &Path) -> String {
    text_of_the_start(hivemind, &w()).into_string().unwrap()
}

fn command_in(text: &str) -> &str {
    let (_, rest) = text.split_once("with this command: ").unwrap();
    let (command, _) = rest.split_once(". Do the work").unwrap();
    command
}

fn path_of_the_program_in(text: &str) -> &Path {
    let path = command_in(text).split('\'').nth(1).unwrap();
    Path::new(path)
}

#[test]
fn an_agent_with_arguments() {
    let agent = TestAgent::that_runs(
        r#"printf '%s\n' "$@" | tell arguments; pwd -P | tell folder; cat | tell input"#,
    );
    let projects = TempDir::new().unwrap();
    let computer = computer_whose_agent_is(
        &[agent.program().to_str().unwrap(), "--in", "a $HOME b"],
        projects.path(),
    );

    assert_eq!(ran(&computer).outcome, "session-started");

    assert_eq!(
        agent.told("arguments"),
        format!("--in\na $HOME b\n{}\n", text_with(&program_of_the_tests()))
    );
    assert_eq!(
        Path::new(agent.told("folder").trim_end()),
        fs::canonicalize(projects.path()).unwrap()
    );
    assert_eq!(agent.told("input"), "");
}

#[test]
fn an_agent_that_is_found_by_its_name() {
    let agent = TestAgent::that_runs("echo yes | tell started");
    let projects = TempDir::new().unwrap();
    let computer = computer_whose_agent_is(&["agent"], projects.path());
    let mut run = run_on(&computer);
    run.env("PATH", format!("{}:{PATH}", agent.folder().display()));

    let ran = ended(&computer, started(&computer, &mut run));

    assert_eq!(ran.outcome, "session-started");
    assert_eq!(agent.told("started"), "yes\n");
}

#[test]
fn the_text_of_a_start() {
    assert_eq!(text_with(Path::new("/usr/local/bin/hivemind")), TEXT);
}

#[test]
fn a_program_that_was_started_by_its_name() {
    let agent = TestAgent::that_runs(r#"printf '%s' "$1" | tell text"#);
    let computer = computer_with(&agent);
    let folder = TempDir::new().unwrap();
    let hivemind = folder.path().join("hivemind");
    copy_a_program(&program_of_the_tests(), &hivemind);

    for start in ["hivemind", "./hivemind"] {
        let mut shell = Command::new("/bin/sh");
        shell
            .args(["-c", &format!(r#"exec {start} "$@""#), "sh"])
            .args(ARGUMENTS_OF_A_RUN);
        let mut run = at_the_home_of(&computer, shell);
        run.current_dir(folder.path())
            .env("PATH", format!("{}:{PATH}", folder.path().display()));

        let ran = ended(&computer, started(&computer, &mut run));

        assert_eq!(ran.outcome, "session-started", "{start}");
        let text = agent.told("text");
        let path = path_of_the_program_in(&text);
        assert!(path.is_absolute(), "{start}");
        assert_eq!(
            fs::canonicalize(path).unwrap(),
            fs::canonicalize(&hivemind).unwrap(),
            "{start}"
        );
        fs::remove_file(agent.folder().join("text")).unwrap();
    }
}

#[test]
fn the_command_of_the_text_is_run() {
    let computer = Computer::new();
    computer.took(W, "Move the button to the left");
    let around = TempDir::new().unwrap();
    let folder = around.path().join("it's here");
    fs::create_dir(&folder).unwrap();
    let hivemind = folder.join("hivemind");
    copy_a_program(Path::new(PROGRAM), &hivemind);

    let output = computer
        .at_home("sh")
        .args(["-c", command_in(&text_with(&hivemind))])
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .ends_with("\n> Move the button to the left\n")
    );
}
