#![cfg(test)]

use std::fs;

use super::{MOVE_IT, Tab, assert_done, list_with, the_work_with};
use crate::leaving_a_session::{assert_ends_without_a_word, ended_for};
use crate::server::Reply;
use crate::session_on_the_record::{address_at_which_nothing_listens, assert_holds_each};

fn list_of_the_work() -> String {
    list_with(&the_work_with(MOVE_IT), "")
}

fn assert_tells_nothing_at_a_start(tab: &Tab) -> String {
    let printed = assert_done(&mut tab.hook());
    assert_eq!(tab.terminal.starts(), [""; 0]);
    printed.output
}

#[test]
fn several_works() {
    let two = format!(r#"{},{{"name":"oil-the-lift"}}"#, the_work_with(MOVE_IT));
    let tab = Tab::whose_list_is(&list_with(&two, ""));

    let output = assert_tells_nothing_at_a_start(&tab);

    assert_holds_each(&output, &["move-the-button", "oil-the-lift"]);
}

#[test]
fn no_work_and_a_place_that_was_not_read() {
    let tab = Tab::whose_list_is(&list_with("", r#","notRead":["Acme"]"#));

    let output = assert_tells_nothing_at_a_start(&tab);

    assert_holds_each(&output, &["Acme"]);
}

#[test]
fn works_that_were_not_read() {
    let list = list_of_the_work();
    for reply in [
        Reply::silence(),
        Reply::of(401, &list),
        Reply::of(200, "{}"),
    ] {
        let tab = Tab::whose_list_is(&list);
        tab.start.session.server.answers_each_list_with(reply);
        assert_tells_nothing_at_a_start(&tab);
    }

    for spoil in [
        |tab: &Tab| {
            let computer = &tab.start.session.computer;
            let address = tab.start.session.server.address();
            computer.replace_in_the_settings(&address, &address_at_which_nothing_listens());
        },
        |tab: &Tab| fs::remove_file(tab.start.session.computer.settings_file()).unwrap(),
        |tab: &Tab| {
            let computer = &tab.start.session.computer;
            computer.replace_in_the_settings(r#""take""#, r#""remind":false,"take""#);
        },
    ] {
        let tab = Tab::whose_list_is(&list);
        spoil(&tab);
        assert_tells_nothing_at_a_start(&tab);
    }
}

#[test]
fn a_person_leaves_and_other_ends() {
    for reason in [r#""prompt_input_exit""#, r#""clear""#, r#""other""#] {
        let tab = Tab::whose_list_is(&list_of_the_work());

        assert_ends_without_a_word(&ended_for(reason, &mut tab.hook()));

        assert_eq!(tab.terminal.starts(), [""; 0], "{reason}");
    }
}
