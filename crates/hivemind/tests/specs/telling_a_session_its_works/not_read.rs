#![cfg(test)]

use std::fs;
use std::thread;

use super::{
    HOLDS_MOVE_THE_BUTTON, Start, assert_says_that_no_works_were_read, list_of, reminder_after,
};
use crate::server::Reply;
use crate::session_on_the_record::{
    PRINTED, SESSION_OF_W, VARIABLE_OF_THE_SESSION, address_at_which_nothing_listens,
    assert_holds_each,
};
use crate::work::{ANOTHER_WORK, W};

fn reaches_no_server(start: &Start) {
    start.session.computer.replace_in_the_settings(
        &start.session.server.address(),
        &address_at_which_nothing_listens(),
    );
}

#[test]
fn the_server_gives_no_list() {
    let without_a_server = Start::of_a_computer_that_takes_no_work();
    reaches_no_server(&without_a_server);
    assert_says_that_no_works_were_read(
        &without_a_server.reminder(),
        &["The server gave no answer"],
    );

    thread::scope(|scope| {
        for (reply, happened) in [
            (
                Reply::silence(),
                "The server gave no answer within 5 seconds.",
            ),
            (Reply::of(401, ""), "401"),
            (Reply::of(404, ""), "404"),
            (Reply::of(500, ""), "500"),
            (Reply::of(200, "{}"), "JSON of another form"),
        ] {
            scope.spawn(move || {
                let start = Start::of_a_computer_that_takes_no_work();
                start.session.server.answers_each_list_with(reply);

                assert_says_that_no_works_were_read(&start.reminder(), &[happened]);

                assert_eq!(start.said().len(), 1, "{happened}");
            });
        }
    });
}

#[test]
fn the_computer_is_not_set_up() {
    let without_settings = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    let settings = without_settings.session.computer.settings_file();
    fs::remove_file(&settings).unwrap();
    assert_says_that_no_works_were_read(
        &without_settings.reminder(),
        &[settings.to_str().unwrap()],
    );
    assert_eq!(without_settings.said(), [""; 0]);

    let without_a_key = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    let key = without_a_key.session.computer.key_file();
    fs::remove_file(&key).unwrap();
    assert_says_that_no_works_were_read(&without_a_key.reminder(), &[key.to_str().unwrap()]);
    assert_eq!(without_a_key.said(), [""; 0]);
}

#[test]
fn a_key_of_the_settings_that_does_not_exist_and_the_telling_is_on_or_off() {
    for remind in ["", r#""remind":false,"#] {
        let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
        let computer = &start.session.computer;
        computer.replace_in_the_settings(
            r#""take":false"#,
            &format!(r#"{remind}"takes":true,"take":false"#),
        );
        let settings = computer.settings_file();

        assert_says_that_no_works_were_read(
            &start.reminder(),
            &[settings.to_str().unwrap(), r#""takes""#],
        );

        assert_eq!(start.said(), [""; 0]);
    }
}

#[test]
fn an_earlier_reminder_in_the_conversation() {
    let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    assert_holds_each(&start.reminder(), &["\n  move-the-button\n"]);
    reaches_no_server(&start);

    let reminder = start.reminder();

    assert_says_that_no_works_were_read(
        &reminder,
        &["also not from an earlier text of this kind in this conversation"],
    );
}

#[test]
fn a_session_that_is_not_known() {
    for id in [None, Some("x")] {
        let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
        let mut hook = start.hook();
        hook.env_remove(VARIABLE_OF_THE_SESSION)
            .envs(id.map(|id| (VARIABLE_OF_THE_SESSION, id)));

        let reminder = reminder_after(&mut hook);

        assert_says_that_no_works_were_read(&reminder, &[VARIABLE_OF_THE_SESSION]);
        assert_eq!(start.said(), [""; 0], "{id:?}");
    }

    let start = Start::answered_with(&list_of(HOLDS_MOVE_THE_BUTTON));
    for work in [W, ANOTHER_WORK] {
        start
            .session
            .computer
            .holds_the_id_of_a_session_of(work, PRINTED);
    }

    let reminder = reminder_after(start.hook().env(VARIABLE_OF_THE_SESSION, SESSION_OF_W));

    assert_says_that_no_works_were_read(&reminder, &[VARIABLE_OF_THE_SESSION, W, ANOTHER_WORK]);
    assert_eq!(start.said(), [""; 0]);
}
