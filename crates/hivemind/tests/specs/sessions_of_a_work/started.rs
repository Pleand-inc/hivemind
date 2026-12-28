#![cfg(test)]

use std::fs;
use std::path::Path;

use hivemind::agent::text_of_the_start;
use tempfile::TempDir;

use crate::agent::{TestAgent, copy_a_program};
use crate::computer::PROGRAM;
use crate::runs::{
    PATH, computer_of, computer_whose_agent_is, ran_on, ran_with, run_of, run_on,
    run_through_a_shell,
};
use crate::server::TestServer;
use crate::work::{W, w};

const TEXT: &str = "hivemind started this session, and nobody sits at the keyboard. It is for the work 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11, which a person handed over on the web. Read what the work asks with this command: '/usr/local/bin/hivemind' work show 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. Do the work as far as opening a pull request, and do not merge it.";
const RUN_THE_COMMAND_OF_THE_TEXT: &str = r#"
command="${1#*with this command: }"
sh -c "${command%. Do the work*}" | tell shown"#;

fn text_with(hivemind: &Path) -> String {
    text_of_the_start(hivemind, &w()).into_string().unwrap()
}

fn path_of_the_program_in(text: &str) -> &Path {
    let (_, command) = text.split_once("with this command: ").unwrap();
    Path::new(command.split('\'').nth(1).unwrap())
}

#[test]
fn an_agent_with_arguments() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(
        r#"printf '%s\n' "$@" | tell arguments; pwd -P | tell folder; cat | tell input"#,
    );
    let projects = TempDir::new().unwrap();
    let computer = computer_whose_agent_is(
        &[agent.program().to_str().unwrap(), "--in", "a $HOME b"],
        &server,
        projects.path(),
    );

    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(
        agent.told("arguments"),
        format!("--in\na $HOME b\n{}\n", text_with(Path::new(PROGRAM)))
    );
    assert_eq!(
        Path::new(agent.told("folder").trim_end()),
        fs::canonicalize(projects.path()).unwrap()
    );
    assert_eq!(agent.told("input"), "");
}

#[test]
fn an_agent_that_is_found_by_its_name() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let projects = TempDir::new().unwrap();
    let computer = computer_whose_agent_is(&["agent"], &server, projects.path());

    let ran =
        ran_with(run_on(&computer).env("PATH", format!("{}:{PATH}", agent.folder().display())));

    assert_eq!(ran.status, Some(0));
    assert_eq!(agent.works_started(), [W]);
}

#[test]
fn a_work_that_asks_something() {
    assert_eq!(text_with(Path::new("/usr/local/bin/hivemind")), TEXT);
}

#[test]
fn a_program_that_was_started_by_its_name() {
    let folder = TempDir::new().unwrap();
    let hivemind = folder.path().join("hivemind");
    copy_a_program(Path::new(PROGRAM), &hivemind);

    for start in ["hivemind", "./hivemind"] {
        let server = TestServer::that_gives_w();
        let agent = TestAgent::that_runs(r#"printf '%s' "$1" | tell text"#);
        let computer = computer_of(&server, &agent);

        let ran = ran_with(
            run_through_a_shell(&computer, &format!(r#"exec {start} "$@""#))
                .current_dir(folder.path())
                .env("PATH", format!("{}:{PATH}", folder.path().display())),
        );

        assert_eq!(ran.status, Some(0), "{start}");
        let text = agent.told("text");
        let path = path_of_the_program_in(&text);
        assert!(path.is_absolute(), "{start}");
        assert_eq!(
            fs::canonicalize(path).unwrap(),
            fs::canonicalize(&hivemind).unwrap(),
            "{start}"
        );
    }
}

#[test]
fn the_command_of_the_text_is_run() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(RUN_THE_COMMAND_OF_THE_TEXT);
    let computer = computer_of(&server, &agent);
    let around = TempDir::new().unwrap();
    let folder = around.path().join("it's here");
    fs::create_dir(&folder).unwrap();
    let hivemind = folder.join("hivemind");
    copy_a_program(Path::new(PROGRAM), &hivemind);

    assert_eq!(ran_with(&mut run_of(&hivemind, &computer)).status, Some(0));

    assert!(
        agent
            .told("shown")
            .ends_with("\n> Move the button to the left\n")
    );
}
