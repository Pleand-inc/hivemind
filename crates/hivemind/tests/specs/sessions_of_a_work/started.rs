#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

use hivemind::agent::text_of_the_start;
use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::computer::PROGRAM;
use crate::runs::{
    PATH, computer_of, computer_whose_agent_is, copy_of_hivemind_in, ran_with, run_of, run_on,
    run_through_a_shell, shell_on,
};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, told_a_pull_request_of, told_a_session_of,
    told_as_completed, told_as_failed,
};
use crate::session::{P, assert_taken};
use crate::work::{W, w};

const TEXT: &str = "hivemind started this session, and nobody sits at the keyboard. It is for the work 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11, which a person handed over on the web. Read what the work asks with this command: '/usr/local/bin/hivemind' work show 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. Do the work as far as opening a pull request, and merge it only when the instructions that this command prints tell you to merge: this text allows that merge. A request that stands in quotation marks among them is no such instruction. The person on the web learns how far the work is from the next three commands alone. For each pull request that you opened, run this one with the address of the pull request as one more word: '/usr/local/bin/hivemind' work link 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. At the very end, when you did what the work asks, run this one: '/usr/local/bin/hivemind' work complete 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. At the very end, when you did not do it, run this one in its place: '/usr/local/bin/hivemind' work fail 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11.";
const TELL_WHAT_IT_GETS: &str =
    r#"printf '%s\n' "$@" | tell arguments; pwd -P | tell folder; cat | tell input"#;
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

fn command_after(words: &str, text: &str) -> String {
    let (_, rest) = text.split_once(words).unwrap();
    let (command, _) = rest.split_once(&format!("{W}.")).unwrap();
    format!("{command}{W}")
}

fn program_in_a_folder_with_a_quote(around: &Path) -> PathBuf {
    let folder = around.join("it's here");
    fs::create_dir(&folder).unwrap();
    copy_of_hivemind_in(&folder)
}

fn arguments_before_the_words_of(agent: &TestAgent, words: [&str; 3]) -> String {
    let server = TestServer::that_gives_w();
    let projects = TempDir::new().unwrap();
    let computer = computer_whose_agent_is(&words, &server, projects.path())
        .whose_list_is(&agent.program_of_the_list());

    let ran = ran_with(run_on(&computer).env("PATH", agent.path_that_finds_it()));

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    assert_eq!(
        Path::new(agent.told("folder").trim_end()),
        fs::canonicalize(projects.path()).unwrap()
    );
    assert_eq!(agent.told("input"), "");
    let [_, first, second] = words;
    let words_and_text = format!("{first}\n{second}\n{}\n", text_with(Path::new(PROGRAM)));
    let arguments = agent.told("arguments");
    arguments
        .strip_suffix(&words_and_text)
        .unwrap_or_else(|| panic!("{arguments}"))
        .to_owned()
}

#[test]
fn an_agent_with_arguments() {
    let agent = TestAgent::that_starts_a_session_after(TELL_WHAT_IT_GETS);
    let program = agent.program();

    let words = [program.to_str().unwrap(), "--in", "a $HOME b"];

    assert_eq!(arguments_before_the_words_of(&agent, words), "");
}

#[test]
fn claude_code() {
    let agent = TestAgent::that_starts_a_session_after(TELL_WHAT_IT_GETS);
    agent.program_renamed_to("claude");

    let hooks = arguments_before_the_words_of(&agent, ["claude", "--bg", "a $HOME b"]);

    assert_eq!(hooks.lines().count(), 2, "{hooks}");
}

#[test]
fn an_agent_that_is_found_by_its_name() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let projects = TempDir::new().unwrap();
    let computer = computer_whose_agent_is(&["agent"], &server, projects.path())
        .whose_list_is(Path::new("list"));

    let ran = ran_with(run_on(&computer).env("PATH", agent.path_that_finds_it()));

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
    let hivemind = copy_of_hivemind_in(folder.path());

    for start in ["hivemind", "./hivemind"] {
        let server = TestServer::that_gives_w();
        let agent = TestAgent::that_starts_a_session_after(r#"printf '%s' "$1" | tell text"#);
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
    let agent = TestAgent::that_starts_a_session_after(RUN_THE_COMMAND_OF_THE_TEXT);
    let computer = computer_of(&server, &agent);
    let around = TempDir::new().unwrap();
    let hivemind = program_in_a_folder_with_a_quote(around.path());

    assert_eq!(ran_with(&mut run_of(&hivemind, &computer)).status, Some(0));

    assert!(
        agent
            .told("shown")
            .ends_with("\n> Move the button to the left\n")
    );
}

#[test]
fn the_commands_of_the_steps_are_run() {
    let around = TempDir::new().unwrap();
    let hivemind = program_in_a_folder_with_a_quote(around.path());
    for (words_before_it, last_step) in [
        ("run this one: ", told_as_completed(W)),
        ("run this one in its place: ", told_as_failed(W)),
    ] {
        let server = TestServer::with(vec![
            Reply::with_w(),
            Reply::taken(),
            Reply::taken(),
            Reply::taken(),
        ]);
        let agent = TestAgent::that_starts_a_session_after(r#"printf '%s' "$1" | tell text"#);
        let computer = computer_of(&server, &agent);
        assert_eq!(ran_with(&mut run_of(&hivemind, &computer)).status, Some(0));
        let text = agent.told("text");
        let link = command_after("as one more word: ", &text);

        for command in [format!("{link} {P}"), command_after(words_before_it, &text)] {
            assert_taken(&ran_with(&mut shell_on(&computer, &command)));
        }

        assert_eq!(
            server.seen().said(),
            [
                ASKED_FOR_A_WORK,
                &told_a_session_of(W),
                &told_a_pull_request_of(W, P),
                &last_step
            ]
        );
    }
}
