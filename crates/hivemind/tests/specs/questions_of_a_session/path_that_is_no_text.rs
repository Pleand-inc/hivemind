#![cfg(all(test, target_os = "linux"))]

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use hivemind::agent::text_of_the_start;
use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::hook_of_claude_code::hook_command_of;
use crate::runs::{computer_whose_agent_is, copy_of_hivemind_in, ran_with, run_of};
use crate::server::{ASKED_FOR_A_WORK, TestServer, told_a_session_of};
use crate::work::{W, w};

fn hivemind_below_a_name_that_is_no_text(around: &TempDir) -> PathBuf {
    let folder = around.path().join(OsStr::from_bytes(b"hive\xffmind"));
    fs::create_dir(&folder).unwrap();
    copy_of_hivemind_in(&folder)
}

fn computer_whose_agent_is_claude(server: &TestServer, agent: &TestAgent) -> Computer {
    computer_whose_agent_is(&["claude", "--bg"], server, agent.folder())
        .whose_list_is(&agent.program_of_the_list())
}

#[test]
fn the_agent_gets_the_text_of_the_start_alone() {
    let around = TempDir::new().unwrap();
    let hivemind = hivemind_below_a_name_that_is_no_text(&around);
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(r#"printf '%s\n' "$@" | tell arguments"#);
    agent.program_renamed_to("claude");
    let computer = computer_whose_agent_is_claude(&server, &agent);

    let ran = ran_with(run_of(&hivemind, &computer).env("PATH", agent.path_that_finds_it()));

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    let text = text_of_the_start(&hivemind, &w());
    assert_eq!(
        fs::read(agent.folder().join("arguments")).unwrap(),
        [b"--bg\n", text.as_bytes(), b"\n"].concat()
    );
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &told_a_session_of(W)]
    );
}

#[test]
fn the_questions_are_shown_as_not_told() {
    let around = TempDir::new().unwrap();
    let hivemind = hivemind_below_a_name_that_is_no_text(&around);
    let server = TestServer::with(Vec::new());
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_whose_agent_is_claude(&server, &agent);

    let ran = ran_with(&mut hook_command_of(&hivemind, &computer, "show"));

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    let line = ran.output.lines().last().unwrap();
    assert!(line.starts_with("questions\tnot told\t"), "{line}");
    assert!(line.contains("no text in UTF-8"), "{line}");
}
