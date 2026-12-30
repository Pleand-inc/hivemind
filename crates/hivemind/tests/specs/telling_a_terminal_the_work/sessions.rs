#![cfg(test)]

use std::process::Command;

use super::{MOVE_IT, Tab, assert_done, list_with, the_work_with, told_move_it};
use crate::companions::OpenSession;
use crate::hook_of_claude_code::{ATTENDED, PROCESS};
use crate::server::Reply;
use crate::session_on_the_record::{Act, CLAIM, NAME, RELEASE, S};
use crate::terminal::TestTerminal;
use crate::work::W;

const WORDS_OF_A_BRIDGE: [&str; 2] = ["--sdk-url", "https://bridge.example/s/1"];

fn assert_prints_the_work_and_tells_nothing(tab: &Tab, command: &mut Command) {
    let printed = assert_done(command);
    assert!(printed.output.contains(NAME), "{}", printed.output);
    assert_eq!(tab.terminal.starts(), [""; 0]);
}

fn assert_tells_nothing_for(session: &str, prepare: impl Fn(&Tab, &mut Command)) {
    let done = |act: Act| act.done_for(NAME, session);
    let tab = Tab::of(
        TestTerminal::new(),
        vec![done(CLAIM), done(RELEASE)],
        Reply::of(200, &list_with(&the_work_with(MOVE_IT), "")),
    );
    for act in [CLAIM, RELEASE] {
        let mut command = tab.act(act);
        prepare(&tab, &mut command);
        assert_prints_the_work_and_tells_nothing(&tab, &mut command);
    }
    let mut hook = tab.hook();
    prepare(&tab, &mut hook);
    assert_done(&mut hook);
    assert_eq!(tab.terminal.starts(), [""; 0]);
}

#[test]
fn sessions_of_nobody_of_the_cloud_and_of_a_work() {
    assert_tells_nothing_for(S, |_, command| {
        command.env(ATTENDED, "0");
    });
    assert_tells_nothing_for(S, |_, command| {
        command.env("CLAUDE_CODE_REMOTE", "true");
    });
    assert_tells_nothing_for(W, |tab, _| {
        tab.start
            .session
            .computer
            .holds_the_id_of_a_session_of(W, S);
    });
}

#[test]
fn variables_that_do_not_say_it() {
    let mut ended = OpenSession::new();
    ended.ends();
    let number_of_no_process = ended.number();
    let spoils: [&dyn Fn(&mut Command); 4] = [
        &|command| {
            command.env_remove(ATTENDED);
        },
        &|command| {
            command.env(ATTENDED, "yes");
        },
        &|command| {
            command.env_remove(PROCESS);
        },
        &|command| {
            command.env(PROCESS, &number_of_no_process);
        },
    ];
    for spoil in spoils {
        let tab = Tab::on_the_work(TestTerminal::new());
        let mut command = tab.act(CLAIM);
        spoil(&mut command);

        assert_prints_the_work_and_tells_nothing(&tab, &mut command);
    }
}

#[test]
fn a_session_through_a_bridge() {
    let mut tab = Tab::on_the_work(TestTerminal::new());
    tab.start.open = OpenSession::with_the_arguments(&WORDS_OF_A_BRIDGE);

    for mut command in tab.the_command_and_the_hook() {
        assert_done(command.env(ATTENDED, "0"));
    }

    assert_eq!(tab.terminal.told(), [told_move_it(), told_move_it()]);
}
