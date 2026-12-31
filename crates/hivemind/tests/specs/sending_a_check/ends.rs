#![cfg(test)]

use std::thread;
use std::time::Duration;

use crate::computer_that_sends::{
    ComputerThatSends, ended_with, running_on, taken, waited_for_the_end, waiting,
};
use crate::runs::ran_with;
use crate::server_of_checks::{Answer, ServerOfChecks};

const FIVE_SECONDS: Duration = Duration::from_secs(5);

#[test]
fn a_check_that_passed() {
    let computer = ComputerThatSends::new();
    let server = ServerOfChecks::that_answers(
        Vec::new(),
        vec![
            taken(),
            waiting(),
            waiting(),
            running_on("studio"),
            running_on("studio"),
            ended_with("0", "all passed"),
        ],
    );
    computer.has_the_server(&server);

    let ran = ran_with(&mut computer.run());

    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.output, "all passed");
    let errors = ran.errors();
    let lines: Vec<_> = errors.lines().collect();
    assert_eq!(
        lines,
        [
            "The check waits for another computer.",
            "The check runs on studio.",
            "The check ended with the status 0.",
        ]
    );
    let heard = server.heard_until_now();
    assert_eq!(heard.len(), 6);
    for pair in heard.windows(2) {
        let [before, after] = pair else {
            panic!("no two requests");
        };
        assert!(after.line.starts_with("GET /checks/"));
        assert!(after.at.duration_since(before.at) >= FIVE_SECONDS);
    }
    computer.assert_that_nothing_temporary_is_left();
}

#[test]
fn a_check_that_failed_and_one_without_an_exit_status() {
    thread::scope(|scope| {
        for (told, output, status, said) in [
            (
                "3",
                "one test failed\n",
                3,
                "The check ended with the status 3.",
            ),
            (
                "null",
                "half of it",
                124,
                "The check was ended, because its time was over or its output too large.",
            ),
        ] {
            scope.spawn(move || {
                let computer = ComputerThatSends::new();

                let ran = computer.ran_with(vec![taken(), ended_with(told, output)]);

                assert_eq!(ran.status, Some(status));
                assert_eq!(ran.output, output);
                assert_eq!(ran.errors(), format!("{said}\n"));
            });
        }
    });
}

#[test]
fn answers_that_tell_no_state() {
    let server = ServerOfChecks::that_answers(
        Vec::new(),
        vec![
            taken(),
            Answer::none(),
            Answer::of(503, ""),
            Answer::of(429, ""),
            Answer::of(200, "{}"),
            ended_with("7", "seven"),
        ],
    );

    let waited = waited_for_the_end(&server);

    let end = waited.end.unwrap();
    assert_eq!((end.exit_status, end.output.as_str()), (Some(7), "seven"));
    assert_eq!(waited.pauses, [FIVE_SECONDS; 5]);
    assert_eq!(server.heard_until_now().len(), 6);
}
