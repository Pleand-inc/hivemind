#![cfg(test)]

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::os::unix::process::CommandExt;
use std::path::Path;

use hivemind::agent::text_of_the_start;
use hivemind::hooks_of_a_session::HooksOfASession;
use hivemind::settings::Program;
use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::computer::{Computer, PROGRAM};
use crate::runs::{
    PATH, computer_whose_agent_is, computer_with, copy_of_hivemind_in, ran_with, run_of, run_on,
};
use crate::server::{ASKED_FOR_A_WORK, TestServer, told_a_session_of};
use crate::work::{W, w};

const TELL_THE_ARGUMENTS: &str = r#"printf '%s\n' "$@" | tell arguments"#;
const SETTINGS_OF_A_PERSON: &str = r#"{"model":"opus"}"#;

fn hooks_that_name(hivemind: &Path) -> String {
    let hook = |act, seconds| {
        format!(
            r#"[{{"hooks":[{{"type":"command","command":{hivemind:?},"args":["question","{act}","{W}"],"timeout":{seconds}}}]}}]"#
        )
    };
    format!(
        r#"{{"hooks":{{"PermissionRequest":{},"PostToolUse":{},"PostToolUseFailure":{}}}}}"#,
        hook("ask", 86400),
        hook("settle", 10),
        hook("settle", 10)
    )
}

fn arguments_with(hooks: &[&str], words: &[&str]) -> String {
    let text = text_of_the_start(Path::new(PROGRAM), &w())
        .into_string()
        .unwrap();
    let arguments = [hooks, words, &[text.as_str()]].concat();
    format!("{}\n", arguments.join("\n"))
}

fn whose_answers_are_off(computer: Computer) -> Computer {
    computer.replace_in_the_settings(r#""take":true"#, r#""take":true,"answers":false"#);
    computer
}

#[test]
fn no_agent_is_named() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(TELL_THE_ARGUMENTS);
    agent.program_renamed_to("claude");
    let computer = computer_with(&format!(
        r#"{{"server":"{}","folder":"/","take":true}}"#,
        server.address()
    ))
    .whose_list_is(&agent.program_of_the_list());
    computer.keeps_as_settings_of_claude_code(SETTINGS_OF_A_PERSON);

    let ran = ran_with(run_on(&computer).env("PATH", agent.path_that_finds_it()));

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    assert_eq!(
        agent.told("arguments"),
        arguments_with(
            &["--settings", &hooks_that_name(Path::new(PROGRAM))],
            &["--bg"]
        )
    );
    assert_eq!(
        computer.text_of_the_settings_of_claude_code(),
        SETTINGS_OF_A_PERSON
    );
    let folder = computer.home().join(".claude");
    assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
}

#[test]
fn a_path_and_words_of_the_person() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(TELL_THE_ARGUMENTS);
    let claude = agent.program_renamed_to("claude");
    let words = ["--bg", "--model", "haiku", "--"];
    let computer = whose_answers_are_off(
        computer_whose_agent_is(
            &[&[claude.to_str().unwrap()], &words[..]].concat(),
            &server,
            agent.folder(),
        )
        .whose_list_is(&agent.program_of_the_list()),
    );

    let ran = ran_with(&mut run_on(&computer));

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    assert_eq!(
        agent.told("arguments"),
        arguments_with(
            &["--settings", &hooks_that_name(Path::new(PROGRAM))],
            &words
        )
    );
}

#[test]
fn a_link_to_the_program() {
    let around = TempDir::new().unwrap();
    let version = around.path().join("hivemind-1.2");
    let links = around.path().join("bin");
    for folder in [&version, &links] {
        fs::create_dir(folder).unwrap();
    }
    let link = links.join("hivemind");
    symlink(copy_of_hivemind_in(&version), &link).unwrap();

    for (word, path) in [
        ("hivemind", format!("{}:{PATH}", links.display())),
        (link.to_str().unwrap(), PATH.to_owned()),
    ] {
        let server = TestServer::that_gives_w();
        let agent = TestAgent::that_starts_a_session_after(r#"printf '%s' "$2" | tell hooks"#);
        let claude = agent.program_renamed_to("claude");
        let computer =
            computer_whose_agent_is(&[claude.to_str().unwrap()], &server, agent.folder())
                .whose_list_is(&agent.program_of_the_list());

        let ran = ran_with(run_of(&link, &computer).arg0(word).env("PATH", path));

        assert_eq!(ran.status, Some(0), "{word}: {}", ran.errors());
        assert_eq!(agent.told("hooks"), hooks_that_name(&link), "{word}");
    }
}

#[test]
fn a_path_of_the_program_that_json_cannot_hold_leaves_the_agent_without_the_hooks() {
    let claude = Program {
        name: "claude".to_owned(),
        arguments: Vec::new(),
    };
    let hivemind = Path::new(OsStr::from_bytes(b"/opt/hive\xffmind"));

    let refusal = HooksOfASession::that_can_be_given_to(&claude, hivemind)
        .err()
        .unwrap();

    assert!(refusal.to_string().contains("no text in UTF-8"));
}

#[test]
fn settings_of_the_person_and_another_program() {
    for (name, words) in [
        ("claude", ["--bg", "--settings", "/srv/s.json"].as_slice()),
        ("claude", &["--settings={}", "--bg"]),
        ("agent", &["--in"]),
        ("claude-work", &["--bg"]),
    ] {
        let server = TestServer::that_gives_w();
        let agent = TestAgent::that_starts_a_session_after(TELL_THE_ARGUMENTS);
        let program = agent.program_renamed_to(name);
        let computer = computer_whose_agent_is(
            &[&[program.to_str().unwrap()], words].concat(),
            &server,
            agent.folder(),
        )
        .whose_list_is(&agent.program_of_the_list());

        let ran = ran_with(&mut run_on(&computer));

        assert_eq!(ran.status, Some(0), "{name}: {}", ran.errors());
        assert_eq!(agent.told("arguments"), arguments_with(&[], words));
        assert_eq!(
            server.seen().said(),
            [ASKED_FOR_A_WORK, &told_a_session_of(W)]
        );
    }
}
