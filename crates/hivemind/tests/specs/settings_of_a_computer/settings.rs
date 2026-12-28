#![cfg(test)]

use std::fs;
use std::path::Path;

use crate::computer::Computer;

fn assert_that_file_and_key_are_named(settings: &str, key: &str) {
    let computer = Computer::with_settings(settings);
    let refusal = computer.refusal_of_the_settings();
    assert!(
        refusal.contains(computer.settings_file().to_str().unwrap()),
        "{settings}: {refusal}"
    );
    assert!(
        refusal.contains(&format!("\"{key}\"")),
        "{settings}: {refusal}"
    );
}

#[test]
fn every_key() {
    let text = r#"{"server":"https://work.example/hivemind","folder":"/srv/projects","take":true,"agent":["/opt/agent","--in"]}"#;
    let computer = Computer::with_settings(text);
    assert_eq!(computer.set_key(b"k-3f9a").status.code(), Some(0));

    let settings = computer.settings();

    assert_eq!(settings.server.text(), "https://work.example/hivemind");
    assert_eq!(settings.folder, Path::new("/srv/projects"));
    assert!(settings.take);
    assert_eq!(settings.agent.program, "/opt/agent");
    assert_eq!(settings.agent.arguments, ["--in"]);
    assert_eq!(fs::read_to_string(computer.settings_file()).unwrap(), text);
}

#[test]
fn no_agent_is_named() {
    let settings =
        Computer::with_settings(r#"{"server":"https://work.example","folder":"/srv","take":true}"#)
            .settings();

    assert_eq!(settings.agent.program, "claude");
    assert_eq!(settings.agent.arguments, ["--bg"]);
}

#[test]
fn a_computer_takes_no_work_without_the_key_take() {
    let settings =
        Computer::with_settings(r#"{"server":"https://work.example","folder":"/srv"}"#).settings();

    assert!(!settings.take);
}

#[test]
fn a_key_that_does_not_exist() {
    assert_that_file_and_key_are_named(
        r#"{"server":"https://work.example","folder":"/srv","takes":true}"#,
        "takes",
    );
}

#[test]
fn a_key_that_is_missing() {
    assert_that_file_and_key_are_named(r#"{"folder":"/srv"}"#, "server");
    assert_that_file_and_key_are_named(r#"{"server":"https://work.example"}"#, "folder");
}

#[test]
fn a_value_of_another_form() {
    for (key, value) in [
        ("take", r#""true""#),
        ("take", "null"),
        ("agent", "[]"),
        ("agent", r#""claude""#),
        ("agent", r#"["claude",1]"#),
    ] {
        assert_that_file_and_key_are_named(
            &format!(r#"{{"server":"https://work.example","folder":"/srv","{key}":{value}}}"#),
            key,
        );
    }
    assert_that_file_and_key_are_named(
        r#"{"server":"https://work.example","folder":"projects"}"#,
        "folder",
    );
    assert_that_file_and_key_are_named(r#"{"server":1,"folder":"/srv"}"#, "server");
}

#[test]
fn a_file_that_is_no_object() {
    for text in ["", "[]", r#"{"server":"https://work.example""#] {
        let computer = Computer::with_settings(text);
        let refusal = computer.refusal_of_the_settings();
        assert!(
            refusal.contains(computer.settings_file().to_str().unwrap()),
            "{text}: {refusal}"
        );
        assert!(refusal.contains("no object in JSON"), "{text}: {refusal}");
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
