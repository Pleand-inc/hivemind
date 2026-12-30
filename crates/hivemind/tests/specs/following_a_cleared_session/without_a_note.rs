#![cfg(test)]

use std::fs;

use super::{R, Window, asked_for_the_works_of, cleared};
use crate::companions::{OpenSession, hook_on};
use crate::server::Reply;
use crate::session_on_the_record::{S, assert_holds_each};
use crate::telling_a_session_its_works::assert_says_that_no_works_were_read;

type Spoil = fn(&Window, &OpenSession);

#[test]
fn no_note() {
    let spoils: [Spoil; 3] = [
        |_, _| {},
        |window, _| fs::write(window.folder_of_the_notes(), "").unwrap(),
        |window, another| {
            cleared(S, &mut hook_on(&window.computer, &another.process));
        },
    ];
    for spoil in spoils {
        let window = Window::answered_with(Vec::new());
        let another = OpenSession::new();
        spoil(&window, &another);

        let reminder = window.reminder_after_a_clear(R);

        assert_eq!(window.arrivals(), [asked_for_the_works_of(R)]);
        let (line, works) = reminder.split_once('\n').unwrap();
        assert_holds_each(
            line,
            &[
                "hivemind has no note of that one",
                "its works were not passed on",
                "`hivemind hook add`",
                "none is kept of a session that hivemind started for a work",
                "When the person asks here for a work by its name, `hivemind work claim` with `--said` takes it over.",
            ],
        );
        assert!(works.starts_with("The record of works, "), "{reminder}");
        assert_holds_each(works, &["Held by this session:\n  none\n"]);
    }
}

#[test]
fn no_note_on_a_computer_that_is_not_set_up() {
    for missing in ["settings.json", "key"] {
        let window = Window::answered_with(vec![Reply::taken()]);
        fs::remove_file(window.computer.folder().join(missing)).unwrap();

        let reminder = window.reminder_after_a_clear(R);

        assert_says_that_no_works_were_read(&reminder, &[]);
    }
}
