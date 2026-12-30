#![cfg(test)]

use std::fs;

use super::{Tab, assert_done, printed_by};
use crate::terminal::{HOLDER, TestTerminal};

pub const LONG_REQUEST: usize = 900_000;

pub fn with_a_long_request(terminal: TestTerminal) -> Tab {
    let texts = format!(r#","request":"{}""#, "a".repeat(LONG_REQUEST));
    Tab::on_the_work_with(&texts, terminal)
}

#[test]
fn a_program_that_cannot_be_started() {
    let tab = Tab::on_the_work(TestTerminal::new());
    let folder = tab.terminal.folder();
    let file = folder.join("file");
    fs::write(&file, "#!/bin/sh\n").unwrap();

    for number in 0..2 {
        let printed = assert_done(tab.the_command_and_the_hook()[number].env_remove(HOLDER));
        for path in [folder.join("missing"), folder.to_owned(), file.clone()] {
            let mut command = &mut tab.the_command_and_the_hook()[number];
            command = command.env(HOLDER, &path);

            assert_eq!(printed_by(command), printed, "{}", path.display());
        }
    }
}

fn assert_changes_nothing(tab: &Tab) {
    for number in 0..2 {
        let printed = assert_done(tab.the_command_and_the_hook()[number].env_remove(HOLDER));

        assert_eq!(
            printed_by(&mut tab.the_command_and_the_hook()[number]),
            printed
        );

        assert_eq!(tab.terminal.starts().len(), number + 1);
    }
}

#[test]
fn a_program_that_prints_and_fails() {
    for end in ["exit 1", "kill -9 $$"] {
        assert_changes_nothing(&Tab::on_the_work(TestTerminal::whose_program_does(
            &format!("cat > /dev/null\necho printed\necho failed >&2\n{end}"),
        )));
    }
}

#[test]
fn a_program_that_prints_a_lot() {
    let tab = Tab::on_the_work(TestTerminal::whose_program_does(
        "cat > /dev/null\nhead -c 1000000 /dev/zero\nhead -c 1000000 /dev/zero >&2\necho whole >> \"$here/whole\"",
    ));

    assert_changes_nothing(&tab);

    assert_eq!(tab.terminal.kept("whole"), "whole\nwhole\n");
}

#[test]
fn a_program_that_does_not_read_its_input() {
    assert_changes_nothing(&with_a_long_request(TestTerminal::whose_program_does(
        "exit",
    )));
}
