#![cfg(test)]

use std::io::Read;
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;

use crate::computer_that_sends::{
    ComputerThatSends, SilentRemote, answer_with_the_check, running_on, taken, waiting,
};
use crate::runs::start;
use crate::server_of_checks::{Answer, ServerOfChecks};

const CANCELED: &str = r#"{"state":"canceled"}"#;

fn assert_that_it_cancels_at(signal: Signal, answers: Vec<Answer>, status: i32) {
    let computer = ComputerThatSends::new();
    let requests = answers.len();
    let canceled = answer_with_the_check(r#""state":"canceled""#);
    let server = ServerOfChecks::that_answers(Vec::new(), [answers, vec![canceled]].concat());
    computer.has_the_server(&server);
    let started = start(&mut computer.run());
    for _ in 0..requests {
        server.next();
    }
    let signaled = Instant::now();

    let ran = started.ended_by(signal);

    assert_eq!(ran.status, Some(status), "{}", ran.errors());
    assert!(signaled.elapsed() < Duration::from_secs(15));
    let [last] = server.heard_until_now().try_into().unwrap();
    assert!(last.line.starts_with("PATCH /checks/"));
    assert_eq!(last.text, CANCELED);
    assert_eq!(ran.output, "");
    computer.assert_that_nothing_temporary_is_left();
}

#[test]
fn a_signal_while_the_check_is_not_over() {
    let running = || vec![taken(), running_on("studio")];
    thread::scope(|scope| {
        for (signal, answers, status) in [
            (Signal::SIGINT, running(), 130),
            (Signal::SIGTERM, running(), 143),
            (Signal::SIGHUP, running(), 129),
            (Signal::SIGINT, vec![taken(), waiting()], 130),
            (Signal::SIGINT, vec![Answer::none()], 130),
        ] {
            scope.spawn(move || assert_that_it_cancels_at(signal, answers, status));
        }
    });
}

#[test]
fn a_signal_while_the_server_is_silent() {
    let computer = ComputerThatSends::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    computer.with_checks.has_the_settings(&address, "");
    let started = start(&mut computer.run());
    let (mut silent, _) = listener.accept().unwrap();
    silent.read_exact(&mut [0; 4]).unwrap();
    let signaled = Instant::now();

    let ran = started.ended_by(Signal::SIGINT);

    assert_eq!(ran.status, Some(130));
    assert!(signaled.elapsed() < Duration::from_secs(15));
    assert!(ran.errors().contains("can go on at the other computer"));
}

#[test]
fn a_signal_before_the_check_was_sent() {
    let computer = ComputerThatSends::new();
    let server = ServerOfChecks::with(&[]);
    computer.has_the_server(&server);
    let remote = SilentRemote::new();
    remote.is_the_remote_of(computer.checkout());
    let started = start(&mut computer.run());

    let ran = thread::scope(|scope| {
        let mut ran = None;
        remote.hears_until_the_other_side_is_gone(|| {
            ran = Some(scope.spawn(|| started.ended_by(Signal::SIGINT)));
        });
        ran.unwrap().join().unwrap()
    });

    assert_eq!(ran.status, Some(130));
    assert!(ran.lasted < Duration::from_secs(15));
    assert_eq!(server.heard_until_now().len(), 0);
    computer.assert_that_nothing_temporary_is_left();
}
