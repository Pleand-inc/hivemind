#![cfg(test)]

use std::fs::File;
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime};

use hivemind::accompanied_session::AccompaniedSession;
use hivemind::load::Load;
use hivemind::round::Rounds;
use hivemind::rounds_of_the_checks::have_a_check_taken;

use crate::agent::write_a_program;
use crate::companions::{Accompanied, OpenSession};
use crate::computer::PROGRAM;
use crate::computer_with_checks::ComputerWithChecks;
use crate::processes::{LONGEST_WAIT, wait_until};
use crate::runs::{PATH, start};
use crate::server_of_checks::{Answer, Said, ServerOfChecks};

const TIME_FOR_A_FIRST_ROUND: Duration = Duration::from_secs(10);
const SHORTEST_TIME_BETWEEN_TWO_ROUNDS: Duration = Duration::from_secs(30);
const LONG_AFTER_EACH_PAUSE: Duration = Duration::from_hours(24);
const SESSIONS_AT_THE_SAME_MOMENT: usize = 8;

struct Companion {
    rounds: Rounds,
    _open: OpenSession,
}

impl Companion {
    fn on(computer: &ComputerWithChecks) -> Self {
        let open = OpenSession::new();
        let home = computer.computer.home();
        let hivemind = home.join("hivemind-of-this-home");
        write_a_program(
            &hivemind,
            &format!(
                "#!/bin/sh\nexec env -i HOME='{}' PATH={PATH} '{PROGRAM}' \"$@\"\n",
                home.display()
            ),
        );
        Self {
            rounds: Rounds {
                own: computer.computer.own(),
                session: AccompaniedSession {
                    process: open.process.clone(),
                    started_by: None,
                    lock_of_the_companion: File::open(PROGRAM).unwrap(),
                },
                hivemind,
                load: || None,
            },
            _open: open,
        }
    }

    fn looks_long_after_the_last_round(&self) {
        have_a_check_taken(&self.rounds, SystemTime::now() + LONG_AFTER_EACH_PAUSE);
    }
}

#[test]
fn a_session_is_open() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("cat file")]);
    computer.takes_checks_of(&server);
    let _accompanied = Accompanied::on(&computer.computer);

    let mut heard: Vec<Said> = Vec::new();
    while !heard.last().is_some_and(Said::tells_an_end) {
        heard.push(server.next());
    }

    assert!(heard[0].asks_for_a_check());
    assert_eq!(heard.last().unwrap().output(), "one\n");
    assert!(
        heard
            .iter()
            .all(|said| said.asks_for_a_check() || said.state().is_some())
    );
}

#[test]
fn a_session_is_open_and_no_repository_is_named() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("cat file")]);
    computer.has_the_settings(&server.address(), "");
    let _accompanied = Accompanied::on(&computer.computer);

    assert_eq!(server.heard_within(TIME_FOR_A_FIRST_ROUND).len(), 0);
}

#[test]
fn two_sessions_are_open() {
    let server = ServerOfChecks::with(&[]);
    let computer = ComputerWithChecks::new();
    computer.takes_checks_of(&server);
    let _first = Accompanied::on(&computer.computer);
    let _second = Accompanied::on(&computer.computer);

    let asks = [server.next_ask(), server.next_ask()];

    let between = asks[1].at.duration_since(asks[0].at);
    assert!(between >= SHORTEST_TIME_BETWEEN_TWO_ROUNDS, "{between:?}");
}

#[test]
fn several_sessions_look_at_the_same_moment() {
    let server = ServerOfChecks::with(&[]);
    let computer = ComputerWithChecks::new();
    computer.takes_checks_of(&server);
    let companion = Companion::on(&computer);
    let later = SystemTime::now() + LONG_AFTER_EACH_PAUSE;

    thread::scope(|scope| {
        for _ in 0..SESSIONS_AT_THE_SAME_MOMENT {
            scope.spawn(|| have_a_check_taken(&companion.rounds, later));
        }
    });

    assert!(server.next().asks_for_a_check());
    assert_eq!(server.heard_within(Duration::from_secs(2)).len(), 0);
}

#[test]
fn the_session_ends_while_the_check_runs() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("touch began; sleep 5; echo done")]);
    computer.takes_checks_of(&server);
    let mut accompanied = Accompanied::on(&computer.computer);
    computer.waits_until_c_has_written("began");

    accompanied.session.ends();
    accompanied.wait_for_the_end_of_the_companion(LONGEST_WAIT);

    assert_eq!(server.next_end().output(), "done\n");
}

#[test]
fn a_busy_computer() {
    let server = ServerOfChecks::with(&[]);
    let computer = ComputerWithChecks::new();
    computer.takes_checks_of(&server);
    computer
        .computer
        .replace_in_the_settings(r#""load":1000"#, r#""load":3"#);
    let mut companion = Companion::on(&computer);
    companion.rounds.load = || {
        Some(Load {
            of_the_last_minute: 30.0,
            processors: 10,
        })
    };

    companion.looks_long_after_the_last_round();
    assert_eq!(server.heard_within(Duration::from_secs(2)).len(), 0);

    companion.rounds.load = || {
        Some(Load {
            of_the_last_minute: 29.9,
            processors: 10,
        })
    };
    companion.looks_long_after_the_last_round();
    assert!(server.next().asks_for_a_check());
}

#[test]
fn a_check_is_at_work() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("touch began; sleep 5")]);
    computer.takes_checks_of(&server);
    let run = start(&mut computer.run());
    computer.waits_until_c_has_written("began");
    let before = computer.last_round_of_the_checks();

    Companion::on(&computer).looks_long_after_the_last_round();

    assert_eq!(computer.last_round_of_the_checks(), before);
    assert_eq!(run.ended().status, Some(0));
    assert_eq!(server.asks_heard_until_now(), 1);
}

fn pauses_after(answers: Vec<Answer>, reads: &[&Path]) -> Vec<u64> {
    let count = answers.len();
    let server = ServerOfChecks::that_answers(answers, Vec::new());
    let computer = ComputerWithChecks::new();
    computer.takes_checks_that_read(reads, &server);
    let pauses = (0..count)
        .map(|_| {
            computer.takes_a_check();
            computer.last_round_of_the_checks().pause
        })
        .collect();
    assert!(!computer.computer.file_of_the_last_round().exists());
    pauses
}

#[test]
fn the_pause() {
    let away = || Answer::of(500, "");
    let check = Answer::with(&ComputerWithChecks::new().check_with("true"));
    let not_there = Path::new("/not-there");

    assert_eq!(pauses_after(vec![Answer::without_a_check()], &[]), [30]);
    assert_eq!(pauses_after(vec![away(), away()], &[]), [60, 120]);
    assert_eq!(pauses_after(vec![Answer::with_retry_after(90)], &[]), [90]);
    assert_eq!(pauses_after(vec![check], &[not_there]), [60]);
}

#[test]
fn a_companion_starts_a_run_of_its_own() {
    let server = ServerOfChecks::with(&[]);
    let computer = ComputerWithChecks::new();
    computer.takes_checks_of(&server);

    Companion::on(&computer).looks_long_after_the_last_round();

    wait_until("the end of the round", || {
        computer.last_round_of_the_checks().met.contains("no check")
    });
}
