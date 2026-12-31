#![cfg(test)]

use std::time::{Duration, Instant};

use super::ends::LEAVES_ITS_GROUP;
use crate::computer_with_checks::ComputerWithChecks;
use crate::processes::wait_until;
use crate::runs::start;
use crate::server_of_checks::{SentCheck, ServerOfChecks};

const TIME_IN_WHICH_THE_COMMAND_ENDS_TOO: Duration = Duration::from_secs(10);
const ANOTHER_CHECK: &str = "7d0c7a52-7a0f-4a53-8c43-1f6b8f0d2c11";

#[test]
fn two_runs_at_once() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("touch began; sleep 5")]);
    computer.takes_checks_of(&server);
    let mut first = start(&mut computer.run());
    computer.waits_until_c_has_written("began");

    let second = computer.takes_a_check();

    assert!(first.still_runs());
    assert_eq!(second.status, Some(1));
    let errors = second.errors();
    assert!(errors.contains("Another run"), "{errors}");
    assert_eq!(first.ended().status, Some(0));
    assert_eq!(server.asks_heard_until_now(), 1);
}

#[test]
fn a_run_that_was_killed() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("touch began; sleep 3600")]);
    computer.takes_checks_of(&server);
    let run = start(&mut computer.run());
    computer.waits_until_c_has_written("began");
    wait_until("the process that sleeps", || {
        !computer.processes_of_c().is_empty()
    });

    run.killed();

    let killed = Instant::now();
    wait_until("the end of the process that slept", || {
        computer.processes_of_c().is_empty()
    });
    assert!(killed.elapsed() < TIME_IN_WHICH_THE_COMMAND_ENDS_TOO);
}

#[test]
fn a_run_after_one_that_was_killed() {
    let computer = ComputerWithChecks::new();
    let script = format!("{LEAVES_ITS_GROUP}; touch began; sleep 3600");
    let another = SentCheck {
        id: ANOTHER_CHECK.to_owned(),
        ..computer.check_with("cat file")
    };
    let server = ServerOfChecks::with(&[computer.check_with(&script), another]);
    computer.takes_checks_of(&server);
    let run = start(&mut computer.run());
    computer.waits_until_c_has_written("began");
    run.killed();

    assert_eq!(computer.takes_a_check().status, Some(0));

    assert_eq!(server.next_end().output(), "one\n");
    computer.assert_that_nothing_of_c_is_left();
}
