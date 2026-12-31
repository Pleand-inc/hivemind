#![cfg(test)]

use std::fs;
use std::thread;
use std::time::Duration;

use hivemind::identifier::Identifier;

use crate::computer_that_sends::{
    ComputerThatSends, ended_with, give_a_remote, taken, waited_for_the_end,
};
use crate::computer_with_checks::Checkout;
use crate::server_of_checks::{Answer, ServerOfChecks};

const FIVE_SECONDS: Duration = Duration::from_secs(5);

#[test]
fn a_check_is_sent() {
    let computer = ComputerThatSends::new();
    let folder = computer.checkout().0.join("src/parts");
    fs::create_dir_all(&folder).unwrap();
    let command = ["make", "-k", "test", "a b", "--organization", "x"];
    let options = ["--organization", "Lifts & Sons", "--ends-after", "60", "--"];
    let words = [&options[..], &command[..]].concat();

    let (line, body) = computer.line_and_body_sent_by(&mut computer.run_in(&folder, &words));

    let id = line
        .strip_prefix("PUT /checks/")
        .unwrap()
        .strip_suffix("?organization=Lifts%20%26%20Sons")
        .unwrap();
    assert!(Identifier::of(id).is_some());
    assert_eq!(body.repository, "engine");
    assert_eq!(body.command, command);
    assert_eq!(body.paths(), ["."]);
    assert_eq!(body.commit(), computer.checkout().commit());
    assert_eq!(body.bundle, None);
    assert_eq!(body.ends_after_seconds, 60);
}

#[test]
fn addresses_of_a_remote() {
    thread::scope(|scope| {
        for address in [
            "https://forge.example/acme/engine",
            "https://forge.example/acme/engine.git/",
            "forge.example:engine.git",
            "/srv/repositories/engine.git",
        ] {
            scope.spawn(move || {
                let computer = ComputerThatSends::whose_checkout_is_made_by(Checkout::at);
                give_a_remote(computer.checkout(), &computer.remote, address);

                let body = computer.body_sent();

                assert_eq!(body.repository, "engine", "{address}");
                assert_eq!(body.ends_after_seconds, 3600);
            });
        }
    });
}

#[test]
fn the_server_is_away_for_a_moment() {
    let server = ServerOfChecks::that_answers(
        Vec::new(),
        vec![
            Answer::none(),
            Answer::of(503, ""),
            Answer::of(200, "{}"),
            ended_with("0", "all passed"),
        ],
    );

    let waited = waited_for_the_end(&server);

    assert_eq!(waited.end.unwrap().exit_status, Some(0));
    assert_eq!(waited.pauses, [FIVE_SECONDS; 3]);
    let [first, second, third, end] = server.heard_until_now().try_into().unwrap();
    assert!(first.line.starts_with("PUT /checks/"));
    for again in [second, third] {
        assert_eq!((&again.line, &again.text), (&first.line, &first.text));
    }
    assert!(end.line.starts_with("GET /checks/"));
}

#[test]
fn a_check_that_the_server_took_is_sent_once() {
    let server =
        ServerOfChecks::that_answers(Vec::new(), vec![taken(), ended_with("0", "all passed")]);

    assert_eq!(
        waited_for_the_end(&server).end.unwrap().exit_status,
        Some(0)
    );

    assert_eq!(server.heard_until_now().len(), 2);
}
