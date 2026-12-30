#![cfg(test)]

use std::thread;
use std::time::{Duration, SystemTime};

use super::{
    HOLDS_PAINT_THE_DOOR, R, Window, asked_for_the_works_of, followed, passed_on, reminder_of,
};
use crate::hook_of_claude_code::said_at_a_start;
use crate::hook_of_claude_code::shown::second_named_by;
use crate::requests_to_the_server::redirects::redirect;
use crate::server::{Reply, Then, answer};
use crate::session_on_the_record::{S, assert_holds_each};
use crate::telling_a_person_what_to_mend::{THE_KEY_IS_NOT_TAKEN, notice_in};
use crate::telling_a_session_its_works::assert_says_that_no_works_were_read;

const ELSEWHERE: &str = "https://elsewhere.example/works";

fn after(pause: Duration, status: u16, body: &str) -> Reply {
    Reply {
        at_once: Vec::new(),
        then: Then::After(pause, answer(status, body)),
    }
}

fn line_for_the_person_after(following: Reply, list: Reply) -> Option<String> {
    let window = Window::answered_with(vec![following]);
    window.server.answers_each_list_with(list);
    window.is_cleared_of(S);
    said_at_a_start(&window.begins_after_a_clear(R)).to_the_person
}

#[test]
fn a_key_that_the_server_does_not_take() {
    let line = line_for_the_person_after(Reply::of(401, ""), Reply::of(401, "")).unwrap();
    assert_eq!(notice_in(&line).cause, THE_KEY_IS_NOT_TAKEN);

    for following in [
        Reply::of(401, ""),
        Reply::of(404, ""),
        redirect(307, ELSEWHERE),
        Reply::silence(),
    ] {
        assert_eq!(line_for_the_person_after(following, passed_on()), None);
    }
}

#[test]
fn an_answer_without_a_list() {
    for following in [
        Reply::of(404, ""),
        Reply::of(401, ""),
        Reply::of(403, ""),
        Reply::of(409, ""),
        Reply::of(500, ""),
        Reply::of(200, "{}"),
        redirect(307, ELSEWHERE),
        Reply::closed(),
    ] {
        let window = Window::answered_with(vec![following]);
        window
            .server
            .answers_each_list_with(Reply::of(200, HOLDS_PAINT_THE_DOOR));

        let reminder = window.reminder_of_r_after_s();

        assert_eq!(
            window.arrivals(),
            [followed(R, &[S]), asked_for_the_works_of(R)]
        );
        assert_holds_each(&reminder, &["Held by this session:\n  paint-the-door\n"]);
    }
}

fn second_of_the_reading_in(reminder: &str) -> SystemTime {
    let (_, after) = reminder.split_once("as hivemind read it at ").unwrap();
    second_named_by(after.split_once(" for this session.").unwrap().0)
}

#[test]
fn the_time_of_the_reading() {
    let pause = Duration::from_secs(3);
    thread::scope(|scope| {
        for (status, body, time_before_the_reading) in [
            (200, super::HOLDS_MOVE_THE_BUTTON, Duration::ZERO),
            (500, "", pause),
        ] {
            scope.spawn(move || {
                let window = Window::answered_with(vec![after(pause, status, body)]);
                window.is_cleared_of(S);
                let began = SystemTime::now();

                let reminder = reminder_of(&window.begins_after_a_clear(R));

                let read = second_of_the_reading_in(&reminder) + Duration::from_secs(1);
                let earliest = began + time_before_the_reading;
                assert!(read > earliest, "{reminder}");
                assert!(read <= earliest + Duration::from_secs(2), "{reminder}");
            });
        }
    });
}

#[test]
fn no_answer() {
    let window = Window::answered_with(vec![Reply::silence()]);

    let reminder = window.reminder_of_r_after_s();

    assert_eq!(window.arrivals(), [followed(R, &[S])]);
    assert_says_that_no_works_were_read(
        reminder.lines().last().unwrap(),
        &["The server gave no answer within 5 seconds."],
    );
}

#[test]
fn neither_answer_gives_a_list() {
    for (list, cause) in [
        (Reply::of(500, ""), "500"),
        (Reply::silence(), "no answer within 5 seconds"),
    ] {
        let window = Window::answered_with(vec![after(Duration::from_secs(2), 500, "")]);
        window.server.answers_each_list_with(list);

        let reminder = window.reminder_of_r_after_s();

        assert_eq!(
            window.arrivals(),
            [followed(R, &[S]), asked_for_the_works_of(R)]
        );
        assert_says_that_no_works_were_read(reminder.lines().last().unwrap(), &[cause]);
    }
}
