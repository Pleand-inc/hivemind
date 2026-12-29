#![cfg(test)]

use std::fs;
use std::path::Path;

use tempfile::TempDir;

use super::{assert_refused_for, errors_of_a_run_refused_with};
use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::runs::{PATH, computer_with, ran_on, ran_with, run_on};
use crate::server::TestServer;

const IS_THE_PROGRAM_OF_THE_LIST_TOO: &str = r#"
case "$1" in
  list | agents)
    printf '%s\n' "$@" | tell arguments
    exec "$here/list"
    ;;
esac"#;

#[test]
fn every_key() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(&format!(
        "{IS_THE_PROGRAM_OF_THE_LIST_TOO}\n{}",
        r#"printf '%s' "$1" | tell first; pwd -P | tell folder"#
    ));
    let projects = TempDir::new().unwrap();
    let text = format!(
        r#"{{"server":"{}/hivemind","folder":{:?},"take":true,"concurrent":100,"agent":[{:?},"--in"],"sessions":[{:?},"list","a $HOME b"]}}"#,
        server.address(),
        projects.path(),
        agent.program(),
        agent.program()
    );
    let computer = computer_with(&text);

    assert_eq!(ran_on(&computer).status, Some(0));

    let requests = server.seen().requests;
    assert_eq!(requests.len(), 2);
    assert!(requests[0].line.starts_with("POST /hivemind/holds "));
    assert_eq!(agent.told("first"), "--in");
    assert_eq!(agent.told("arguments"), "list\na $HOME b\n");
    assert_eq!(
        Path::new(agent.told("folder").trim_end()),
        fs::canonicalize(projects.path()).unwrap()
    );
    assert_eq!(fs::read_to_string(computer.settings_file()).unwrap(), text);
}

#[test]
fn no_agent_is_named() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(&format!(
        "{IS_THE_PROGRAM_OF_THE_LIST_TOO}\n{}",
        r#"printf '%s' "$1" | tell first"#
    ));
    fs::rename(agent.program(), agent.folder().join("claude")).unwrap();
    let computer = computer_with(&format!(
        r#"{{"server":"{}","folder":"/","take":true}}"#,
        server.address()
    ));

    let ran =
        ran_with(run_on(&computer).env("PATH", format!("{}:{PATH}", agent.folder().display())));

    assert_eq!(ran.status, Some(0));
    assert_eq!(agent.told("first"), "--bg");
    assert_eq!(agent.told("arguments"), "agents\n--json\n");
}

#[test]
fn a_key_that_does_not_exist() {
    let errors = errors_of_a_run_refused_with(|server| {
        format!(r#"{{"server":"{server}","folder":"/","take":true,"takes":true}}"#)
    });

    for key in [
        "takes",
        "server",
        "folder",
        "take",
        "concurrent",
        "agent",
        "sessions",
    ] {
        assert!(errors.contains(&format!("\"{key}\"")), "{key}: {errors}");
    }
}

#[test]
fn a_number_of_another_form() {
    for number in ["0", "101", "-1", "1.5", r#""2""#] {
        let errors = errors_of_a_run_refused_with(|server| {
            format!(r#"{{"server":"{server}","folder":"/","take":true,"concurrent":{number}}}"#)
        });

        assert!(
            errors.contains("the value of \"concurrent\" cannot be used"),
            "{number}: {errors}"
        );
    }
}

#[test]
fn a_key_that_is_missing() {
    assert_refused_for("server", |_| r#"{"folder":"/","take":true}"#.to_owned());
    assert_refused_for("folder", |server| {
        format!(r#"{{"server":"{server}","take":true}}"#)
    });
}

#[test]
fn a_value_of_another_form() {
    for (key, value) in [
        ("take", r#""true""#),
        ("take", "null"),
        ("agent", "[]"),
        ("agent", r#""claude""#),
        ("agent", r#"["claude",1]"#),
        ("sessions", "[]"),
        ("sessions", r#""claude agents --json""#),
    ] {
        assert_refused_for(key, |server| {
            let taking = if key == "take" { "" } else { r#""take":true,"# };
            format!(r#"{{"server":"{server}","folder":"/",{taking}"{key}":{value}}}"#)
        });
    }
    assert_refused_for("folder", |server| {
        format!(r#"{{"server":"{server}","folder":"projects","take":true}}"#)
    });
    assert_refused_for("server", |_| {
        r#"{"server":1,"folder":"/","take":true}"#.to_owned()
    });
}

#[test]
fn a_file_that_is_no_object() {
    for text in ["", "[]", r#"{"server":"https://work.example""#] {
        let errors = errors_of_a_run_refused_with(|_| text.to_owned());

        assert!(errors.contains("no object in JSON"), "{text}: {errors}");
    }
}

#[test]
fn a_file_that_is_missing_is_named() {
    let computer = Computer::new();

    assert!(
        computer
            .refusal_of_the_settings()
            .contains(computer.settings_file().to_str().unwrap())
    );
}
