#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use hivemind::moment::millisecond_of;

use crate::companions::OpenSession;
use crate::computer::{Computer, mode_of};
use crate::session_on_the_record::S;
use crate::sessions_of_a_work::open_files::texts_under;
use crate::signs_of_a_session::{
    ASKING, GONE, IDLE, ListedSession, R, WORKING, Window, listed, listed_with, sign_of,
};
use crate::timed_rounds::moment_at;

const NOW: u64 = 10_000;

impl Computer {
    fn file_of_the_reading(&self) -> PathBuf {
        self.folder().join("listed.json")
    }

    fn keeps_as_the_reading(&self, second: u64, entries: &[(&OpenSession, &str, &str)]) {
        let at = millisecond_of(moment_at(second).by_the_day);
        let entries: Vec<_> = entries
            .iter()
            .map(|(open, session, state)| {
                let number = open.process.number;
                format!(r#"{{"process":{number},"session":"{session}","state":"{state}"}}"#)
            })
            .collect();
        let entries = entries.join(",");
        fs::write(
            self.file_of_the_reading(),
            format!(r#"{{"at":{at},"sessions":[{entries}]}}"#),
        )
        .unwrap();
    }
}

fn id_of_the_session(number: usize) -> String {
    format!("{number:08}-7b1f-4a86-9d0e-5c2b8f7e6a14")
}

#[test]
fn eight_open_sessions() {
    let ListedSession { session, .. } = ListedSession::new();
    let mut windows: Vec<_> = (0..8)
        .map(|_| Window::on(&session.computer, OpenSession::new()))
        .collect();
    let list: Vec<_> = windows
        .iter()
        .enumerate()
        .map(|(number, window)| listed("idle", &id_of_the_session(number), &window.open.process))
        .collect();
    session.agent.keeps_as_the_list(&list);

    for look in 0..6 {
        for (second, window) in (look * 10..).zip(&mut windows) {
            window.is_looked_at(second);
        }
    }

    let starts = session.agent.starts_of_the_list();
    assert!((6..=13).contains(&starts), "{starts}");
    let mut said = session.server.arrivals_since_the_last_look();
    said.sort_unstable();
    let signs: Vec<_> = (0..8)
        .map(|number| sign_of(&id_of_the_session(number), IDLE))
        .collect();
    assert_eq!(said, signs);
}

#[test]
fn a_reading_that_is_too_old() {
    for (age, body, starts) in [(5, IDLE, 0), (6, WORKING, 1), (9, WORKING, 1)] {
        let mut signs = ListedSession::new().timed();
        signs.is_listed_with("busy");
        signs
            .session
            .computer
            .keeps_as_the_reading(NOW - age, &[(&signs.window.open, S, "idle")]);

        assert_eq!(signs.says_at(NOW), [sign_of(S, body)], "{age}");
        assert_eq!(signs.session.agent.starts_of_the_list(), starts, "{age}");
    }
}

#[test]
fn the_reading_at_the_end() {
    let mut signs = ListedSession::new().timed();
    assert_eq!(signs.says_at(NOW - 10), [sign_of(S, IDLE)]);
    let second = OpenSession::new();
    signs.window.open.is_killed();
    signs
        .session
        .agent
        .keeps_as_the_list(&[listed("idle", R, &second.process)]);
    signs.session.computer.keeps_as_the_reading(
        NOW - 1,
        &[(&signs.window.open, S, "idle"), (&second, S, "idle")],
    );

    assert_eq!(
        signs.says_when_it_is_found_ended_at(NOW),
        [sign_of(S, GONE)]
    );
}

#[test]
fn a_person_with_two_folders_of_claude_code() {
    let mut signs = ListedSession::new().timed();
    let mut second = Window::on(&signs.session.computer, OpenSession::new());
    assert_eq!(signs.says_at(NOW), [sign_of(S, IDLE)]);

    signs
        .session
        .agent
        .keeps_as_the_list(&[listed("idle", R, &second.open.process)]);
    second.is_looked_at(NOW + 1);

    assert_eq!(
        signs.session.server.arrivals_since_the_last_look(),
        [sign_of(R, IDLE)]
    );
}

fn breaks_the_reading(computer: &Computer, _: &OpenSession) {
    fs::write(computer.file_of_the_reading(), "{").unwrap();
}

fn puts_the_reading_an_hour_later(computer: &Computer, open: &OpenSession) {
    computer.keeps_as_the_reading(NOW + 3_600, &[(open, S, "working")]);
}

fn keeps_the_reading_from_being_written(computer: &Computer, _: &OpenSession) {
    fs::create_dir(computer.folder().join("listed.json.new")).unwrap();
}

#[test]
fn what_was_read_cannot_be_used() {
    for makes_it_useless in [
        breaks_the_reading,
        puts_the_reading_an_hour_later,
        keeps_the_reading_from_being_written,
    ] {
        let mut signs = ListedSession::new().timed();
        makes_it_useless(&signs.session.computer, &signs.window.open);

        assert_eq!(signs.says_at(NOW), [sign_of(S, IDLE)]);
    }
}

#[test]
fn what_is_kept() {
    let mut signs = ListedSession::new().timed();
    let entry = listed_with(
        r#","name":"Move the button","cwd":"/Users/ada/engine","kind":"interactive","startedAt":1798589931781,"status":"waiting","waitingFor":"permission prompt""#,
        S,
        &signs.window.open.process,
    );
    signs.session.agent.keeps_as_the_list(&[entry]);

    assert_eq!(signs.says_at(NOW), [sign_of(S, ASKING)]);

    let computer = &signs.session.computer;
    let reading = fs::read_to_string(computer.file_of_the_reading()).unwrap();
    assert!(reading.contains(S), "{reading}");
    assert_eq!(mode_of(&computer.file_of_the_reading()), 0o600);
    for text in texts_under(&computer.folder()) {
        for unkept in [
            "Move the button",
            "/Users/ada/engine",
            "interactive",
            "1798589931781",
            "permission prompt",
        ] {
            assert!(!text.contains(unkept), "{unkept}: {text}");
        }
    }
}
