#![cfg(test)]

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::process::Command;

use tempfile::TempDir;

use super::{Tab, assert_done, told_move_it};
use crate::terminal::{HOLDER, TestTerminal, put_the_program_into, starts_in};
use crate::work::KEY;

const KEEPS_WHAT_IT_HAS: &str = r#"
printf '%s\n' "$@" > "$here/arguments"
pwd -P > "$here/folder"
env > "$here/environment"
exec 7< "$here/manner" 8>&1 9>&2
for file in /dev/fd/*; do
  [ "${file##*/}" -gt 2 ] && [ -f "$file" ] && cat "$file" >> "$here/open-files"
done
true"#;
const ADDED_BY_THE_SHELL_OF_THE_TEST: [&str; 3] = ["PWD", "SHLVL", "_"];
const ADDED_BY_MACOS: &str = "__CF_USER_TEXT_ENCODING";

fn variables_of(command: &Command) -> BTreeMap<String, String> {
    command
        .get_envs()
        .map(|(name, value)| [name, value.unwrap()].map(|text| text.to_str().unwrap().to_owned()))
        .map(|[name, value]| (name, value))
        .collect()
}

fn variables_in(environment: &str) -> BTreeMap<String, String> {
    environment
        .lines()
        .map(|line| line.split_once('=').unwrap())
        .filter(|(name, _)| !ADDED_BY_THE_SHELL_OF_THE_TEST.contains(name))
        .filter(|(name, _)| *name != ADDED_BY_MACOS)
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

#[test]
fn what_the_program_gets() {
    for number in 0..2 {
        let terminal = TestTerminal::whose_program_keeps_its_input_and(KEEPS_WHAT_IT_HAS);
        let tab = Tab::on_the_work(terminal);
        let folder = TempDir::new().unwrap();
        let mut command = tab
            .the_command_and_the_hook()
            .into_iter()
            .nth(number)
            .unwrap();
        command
            .current_dir(folder.path())
            .env("KEPT", "as-it-was")
            .env("HANJI_AGENT_SECRET", "s3cret");

        assert_done(&mut command);

        assert_eq!(tab.terminal.told(), [told_move_it()]);
        assert_eq!(tab.terminal.kept("arguments"), "tell\n");
        assert_eq!(tab.terminal.kept("folder"), "/\n");
        assert_eq!(
            variables_in(&tab.terminal.kept("environment")),
            variables_of(&command)
        );
    }
}

#[test]
fn a_path_that_a_shell_would_read_otherwise() {
    let around = TempDir::new().unwrap();
    let folder = around.path().join("Ada's $HOME; exit");
    fs::create_dir(&folder).unwrap();
    let name = "a program's $0; exit";
    put_the_program_into(&folder, name, "cat > /dev/null");
    let tab = Tab::on_the_work(TestTerminal::new());

    assert_done(tab.the_command_and_the_hook()[0].env(HOLDER, folder.join(name)));

    assert_eq!(starts_in(&folder).len(), 1);
}

#[test]
fn the_key_in_what_the_program_has() {
    for number in 0..2 {
        let terminal = TestTerminal::whose_program_keeps_its_input_and(KEEPS_WHAT_IT_HAS);
        let tab = Tab::on_the_work(terminal);

        assert_done(&mut tab.the_command_and_the_hook()[number]);

        assert_eq!(tab.start.session.computer.key(), KEY);
        for (name, held) in [
            ("inputs", "Move it"),
            ("arguments", "tell"),
            ("environment", "HOME="),
            ("open-files", "exec 7<"),
        ] {
            let kept = tab.terminal.kept(name);
            assert!(kept.contains(held), "{name}: {kept}");
            assert!(!kept.contains(KEY), "{name}: {kept}");
        }
    }
}

#[test]
fn what_was_printed_when_the_program_began() {
    for number in 0..2 {
        let tab = Tab::on_the_work(TestTerminal::whose_program_does(
            r#"cp "$here/printed" "$here/printed-before""#,
        ));
        let mut command = tab
            .the_command_and_the_hook()
            .into_iter()
            .nth(number)
            .unwrap();
        let printed = File::create(tab.terminal.folder().join("printed")).unwrap();

        let status = command.stdout(printed).status().unwrap();

        assert!(status.success());
        let whole = tab.terminal.kept("printed");
        assert!(whole.contains("move-the-button"), "{whole}");
        assert_eq!(tab.terminal.kept("printed-before"), whole);
    }
}
