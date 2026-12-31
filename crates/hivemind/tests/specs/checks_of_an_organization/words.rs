#![cfg(test)]

use std::thread;
use std::time::{Duration, Instant};

use hivemind::address::Address;
use hivemind::identifier::Identifier;
use hivemind::key;
use hivemind::line_of_the_checks::{EndOfACheck, Reason, Reception, ToldCheck};
use hivemind::requests::Server;

use crate::computer::Computer;
use crate::computer_with_checks::{ComputerWithChecks, returned};
use crate::runs::start;
use crate::server_of_checks::{Answer, C, ServerOfChecks};
use crate::work::KEY;

const TIME_BETWEEN_TWO_WORDS: Duration = Duration::from_secs(20);
const TIME_TO_END_WHAT_RUNS: Duration = Duration::from_secs(10);

fn assert_that_the_check_ends_after(answer: Answer) {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::that_answers(
        vec![Answer::with(&computer.check_with("sleep 3600"))],
        vec![Answer::with_the_state("running"), answer],
    );
    computer.takes_checks_of(&server);
    let run = start(&mut computer.run());
    assert!(server.next().asks_for_a_check());
    assert_eq!(server.next().state().unwrap(), "running");

    let answered = server.next().at;
    let ran = run.ended();

    assert!(answered.elapsed() < TIME_TO_END_WHAT_RUNS);
    assert_eq!(ran.status, Some(1));
    computer.assert_that_nothing_of_c_is_left();
    assert_eq!(server.heard_until_now().len(), 0);
}

#[test]
fn the_sender_ended_the_check() {
    thread::scope(|scope| {
        for answer in [
            Answer::with_the_state("canceled"),
            Answer::of(404, "{}"),
            Answer::of(409, "{}"),
        ] {
            scope.spawn(|| assert_that_the_check_ends_after(answer));
        }
    });
}

#[test]
fn the_server_is_away() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::that_answers(
        vec![Answer::with(&computer.check_with("sleep 25; echo done"))],
        vec![Answer::none(), Answer::of(200, "{}"), Answer::of(503, "")],
    );
    computer.takes_checks_of(&server);

    assert_eq!(computer.takes_a_check().status, Some(0));

    let first = server.next_end();
    let second = server.next_end();
    assert_eq!(first.output(), "done\n");
    assert_eq!(first.text, second.text);
    let between = second.at.duration_since(first.at);
    assert!(between >= TIME_BETWEEN_TWO_WORDS && between < TIME_BETWEEN_TWO_WORDS * 2);
}

#[test]
fn the_server_stays_away() {
    let server = ServerOfChecks::that_answers(Vec::new(), vec![Answer::of(503, ""); 40]);
    let computer = Computer::with_the_key(KEY);
    let server_of_the_run = Server::at(
        Address::of(&server.address()).unwrap(),
        key::of_this_computer(&computer.own()).unwrap(),
    );
    let mut told = ToldCheck::given_at(
        Instant::now(),
        server_of_the_run,
        Identifier::of(C).unwrap(),
    );
    let end = EndOfACheck::Returned {
        reason: Reason::NoClosedPlace,
    };
    let mut pauses = Vec::new();

    let reception = told.tell_the_end(&end, |pause| pauses.push(pause));

    assert_eq!(reception, Reception::NotTaken);
    assert_eq!(pauses, [TIME_BETWEEN_TWO_WORDS; 30]);
    assert_eq!(
        server.texts_heard_until_now(),
        vec![returned("no-closed-place"); 31]
    );
}
