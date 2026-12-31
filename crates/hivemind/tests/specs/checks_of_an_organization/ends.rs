#![cfg(test)]

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::computer_with_checks::{ComputerWithChecks, returned};
use crate::processes::wait_until;
use crate::runs::start;
use crate::server_of_checks::{Answer, SentCheck, ServerOfChecks, TOLD_THAT_IT_RUNS};

pub const LEAVES_ITS_GROUP: &str =
    r#"perl -MPOSIX -e 'fork and exit; setsid; exec "sleep", "3600"'"#;
const TIME_TO_END_WHAT_RUNS: Duration = Duration::from_secs(10);
const ENDED_BY_ITS_LIMITS: &str = r#"{"state":"ended","exitStatus":null,"output":""}"#;

#[test]
fn a_long_check() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("sleep 45")]);
    computer.takes_checks_of(&server);

    assert_eq!(computer.takes_a_check().status, Some(0));

    let states: Vec<_> = server
        .heard_until_now()
        .iter()
        .skip(1)
        .map(|said| said.state().unwrap())
        .collect();
    assert_eq!(states, ["running", "running", "running", "ended"]);
}

#[test]
fn the_time_is_over() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[SentCheck {
        ends_after_seconds: 2,
        ..computer.check_with("sleep 3600 & touch began; sleep 3600")
    }]);
    computer.takes_checks_of(&server);
    let run = start(&mut computer.run());
    computer.waits_until_c_has_written("began");
    let began = Instant::now();
    wait_until("both processes", || computer.processes_of_c().len() >= 2);

    let end = server.next_end();

    assert!(began.elapsed() < TIME_TO_END_WHAT_RUNS);
    assert_eq!(end.text, ENDED_BY_ITS_LIMITS);
    assert_eq!(run.ended().status, Some(0));
    computer.assert_that_nothing_of_c_is_left();
}

#[test]
fn a_command_that_a_signal_ends() {
    let computer = ComputerWithChecks::new();
    let end = computer.end_of(computer.check_with("kill -9 $$"));
    assert_eq!(end, r#"{"state":"ended","exitStatus":137,"output":""}"#);
}

#[test]
fn a_long_output() {
    let computer = ComputerWithChecks::new();
    let output =
        computer.output_of("printf first; head -c 1000000 /dev/zero | tr '\\0' a; printf last");
    assert_eq!(output.len(), 1_000_000);
    assert!(output.ends_with("aaalast"));
    assert!(!output.contains("first"));

    let output = computer.output_of(r"printf '\377\033[31m\t\n\r'");
    assert_eq!(output, "\u{fffd}[31m\t\n");

    let end = computer.end_of(computer.check_with("yes"));
    assert!(end.starts_with(r#"{"state":"ended","exitStatus":null,"output":"y\n"#));
}

#[test]
fn a_computer_that_cannot_prepare_a_check() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("true")]);
    computer.takes_checks_that_read(&[Path::new("/not-there")], &server);

    assert_eq!(computer.takes_a_check().status, Some(0));

    assert!(server.next().asks_for_a_check());
    assert_eq!(
        server.texts_heard_until_now(),
        [TOLD_THAT_IT_RUNS.to_owned(), returned("not-prepared")]
    );
}

fn assert_that_nothing_stays_behind(
    way_to_end: &str,
    seconds: u64,
    words: Vec<Answer>,
) -> Vec<String> {
    let computer = ComputerWithChecks::new();
    let script = format!(
        "{LEAVES_ITS_GROUP}; mkdir locked; touch locked/file; chmod 500 locked; touch began; {way_to_end}"
    );
    let check = SentCheck {
        ends_after_seconds: seconds,
        ..computer.check_with(&script)
    };
    let server = ServerOfChecks::that_answers(vec![Answer::with(&check)], words);
    computer.takes_checks_of(&server);
    let run = start(&mut computer.run());
    computer.waits_until_c_has_written("began");
    wait_until("the process that left its group", || {
        !computer.processes_of_c().is_empty()
    });

    run.ended();

    computer.assert_that_nothing_of_c_is_left();
    server
        .texts_heard_until_now()
        .into_iter()
        .filter(|text| text.contains("ended"))
        .collect()
}

#[test]
fn a_process_that_stays_behind() {
    thread::scope(|scope| {
        let ended =
            scope.spawn(|| assert_that_nothing_stays_behind("sleep 2; exit 0", 60, Vec::new()));
        let past_its_time =
            scope.spawn(|| assert_that_nothing_stays_behind("sleep 3600", 3, Vec::new()));
        let canceled = scope.spawn(|| {
            let words = vec![
                Answer::with_the_state("running"),
                Answer::with_the_state("canceled"),
            ];
            assert_that_nothing_stays_behind("sleep 3600", 60, words)
        });

        assert_eq!(
            ended.join().unwrap(),
            [r#"{"state":"ended","exitStatus":0,"output":""}"#]
        );
        assert_eq!(past_its_time.join().unwrap(), [ENDED_BY_ITS_LIMITS]);
        assert_eq!(canceled.join().unwrap(), [""; 0]);
    });
}
