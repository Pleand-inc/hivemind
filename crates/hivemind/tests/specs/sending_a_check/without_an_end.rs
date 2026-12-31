#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use crate::computer_that_sends::{
    ADDRESS_OF_THE_REMOTE, ComputerThatSends, SilentRemote, Waited, answer_with_the_check,
    ended_with, give_a_remote, refusal, running_on, taken, waited_for_the_end, waiting,
};
use crate::computer_with_checks::{Checkout, git};
use crate::runs::ran_with;
use crate::server_of_checks::{Answer, C, O, ServerOfChecks};
use crate::work::KEY;

const CANCELED: &str = r#"{"state":"canceled"}"#;
const BYTES_OF_A_LARGE_FILE: usize = 3_100_000;
const WITHOUT_AN_END: &str = "No other computer ran the command to its end. ";
const CAN_GO_ON: &str = "the check can go on at the other computer";

fn line_when_nothing_is_sent(break_it: impl FnOnce(&ComputerThatSends) -> PathBuf) -> String {
    let computer = ComputerThatSends::new();
    let server = ServerOfChecks::with(&[]);
    computer.has_the_server(&server);
    let folder = break_it(&computer);
    let ran = ran_with(&mut computer.run_in(&folder, &crate::computer_that_sends::WORDS));
    assert_eq!(ran.status, Some(75), "{}", ran.errors());
    assert_eq!(ran.output, "");
    assert_eq!(server.heard_until_now().len(), 0);
    computer.assert_that_nothing_temporary_is_left();
    let errors = ran.errors();
    let [line] = errors.lines().collect::<Vec<_>>().try_into().unwrap();
    line.strip_prefix(WITHOUT_AN_END).unwrap().to_owned()
}

fn bytes_that_cannot_be_compressed() -> Vec<u8> {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut bytes = Vec::new();
    while bytes.len() < BYTES_OF_A_LARGE_FILE {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.extend(state.to_le_bytes());
    }
    bytes
}

fn checkout_of(computer: &ComputerThatSends) -> PathBuf {
    computer.checkout().0.clone()
}

fn empty_repository_in(computer: &ComputerThatSends) -> PathBuf {
    let folder = computer.home().join("empty");
    fs::create_dir(&folder).unwrap();
    git(&folder, &["init", "--quiet"]);
    git(&folder, &["remote", "add", "origin", ADDRESS_OF_THE_REMOTE]);
    folder
}

type Break = fn(&ComputerThatSends) -> PathBuf;

const WAYS_TO_SEND_NOTHING: [(&str, Break); 10] = [
    ("key", |computer| {
        fs::remove_file(computer.with_checks.computer.key_file()).unwrap();
        checkout_of(computer)
    }),
    ("settings", |computer| {
        fs::remove_file(computer.with_checks.computer.settings_file()).unwrap();
        checkout_of(computer)
    }),
    ("no repository", |computer| computer.home().to_owned()),
    ("no commit", empty_repository_in),
    ("no remote", |computer| {
        git(&computer.checkout().0, &["remote", "remove", "origin"]);
        checkout_of(computer)
    }),
    ("no name", |computer| {
        let checkout = Checkout::at(computer.home().join("another"));
        give_a_remote(
            &checkout,
            &computer.home().join("remotes/a b.git"),
            "/srv/a b.git",
        );
        checkout.0
    }),
    ("dry-run", |computer| {
        let folder = computer.checkout().0.join("new");
        fs::create_dir(&folder).unwrap();
        git(&folder, &["init", "--quiet"]);
        checkout_of(computer)
    }),
    ("ls-remote", |computer| {
        fs::remove_dir_all(&computer.remote).unwrap();
        checkout_of(computer)
    }),
    ("more than 20", |computer| {
        for number in 0..20 {
            Checkout::at(computer.checkout().0.join(format!("part-{number}")));
        }
        checkout_of(computer)
    }),
    ("3000000", |computer| {
        let file = computer.checkout().0.join("large");
        fs::write(file, bytes_that_cannot_be_compressed()).unwrap();
        checkout_of(computer)
    }),
];

#[test]
fn nothing_is_sent() {
    thread::scope(|scope| {
        for (names, break_it) in WAYS_TO_SEND_NOTHING {
            scope.spawn(move || {
                let line = line_when_nothing_is_sent(break_it);
                assert!(line.contains(names), "{names}: {line}");
            });
        }
    });
}

#[test]
fn a_remote_that_stays_silent() {
    let computer = ComputerThatSends::new();
    let server = ServerOfChecks::with(&[]);
    computer.has_the_server(&server);
    let remote = SilentRemote::new();
    remote.is_the_remote_of(computer.checkout());

    let ran = thread::scope(|scope| {
        let ran = scope.spawn(|| ran_with(&mut computer.run()));
        remote.hears_until_the_other_side_is_gone(|| {});
        ran.join().unwrap()
    });

    assert_eq!(ran.status, Some(75));
    assert!(ran.lasted >= Duration::from_secs(30));
    assert!(ran.errors().contains("did not tell its branches"));
    assert_eq!(server.heard_until_now().len(), 0);
    computer.assert_that_nothing_temporary_is_left();
}

#[test]
fn the_server_refuses() {
    let identifiers = format!(r#""code":"ambiguous-organization","organizations":["{O}","{C}"]"#);
    thread::scope(|scope| {
        for (status, error, names) in [
            (409, r#""code":"no-computer""#, ["hivemind check take"; 2]),
            (409, r#""code":"no-database""#, ["database"; 2]),
            (409, r#""code":"unknown-organization""#, ["Acme"; 2]),
            (409, identifiers.as_str(), [O, C]),
            (413, r#""code":"too-large""#, ["3000000"; 2]),
            (400, r#""code":"no-form""#, ["no-form"; 2]),
        ] {
            scope.spawn(move || {
                let computer = ComputerThatSends::new();
                let server = ServerOfChecks::that_answers(Vec::new(), vec![refusal(status, error)]);
                computer.has_the_server(&server);

                let ran = ran_with(&mut computer.run());

                assert_eq!(ran.status, Some(75));
                assert_eq!(ran.output, "");
                assert_eq!(server.heard_until_now().len(), 1);
                let errors = ran.errors();
                assert_eq!(errors.lines().count(), 1);
                for name in names {
                    assert!(errors.contains(name), "{name}: {errors}");
                }
                for hidden in [KEY, "make"] {
                    assert!(!errors.replace("makes", "").contains(hidden), "{errors}");
                }
            });
        }
    });
}

fn canceled_after(answers: Vec<Answer>) -> (Waited, usize) {
    let server = ServerOfChecks::that_answers(Vec::new(), answers);
    let waited = waited_for_the_end(&server);
    let mut heard = server.heard_until_now();
    let last = heard.pop().unwrap();
    assert!(last.line.starts_with("PATCH /checks/"));
    assert_eq!(last.text, CANCELED);
    assert!(heard.iter().all(|said| !said.line.starts_with("PATCH")));
    assert_eq!(waited.end.as_ref().unwrap_err().status(), 75);
    (waited, heard.len())
}

#[test]
fn nobody_comes_for_the_check() {
    let answers = [vec![taken()], vec![waiting(); 24]].concat();

    let (waited, heard) = canceled_after(answers);

    assert_eq!(heard, 25);
    assert_eq!(
        waited.pauses.iter().sum::<Duration>(),
        Duration::from_secs(120)
    );
    assert_eq!(waited.said, ["The check waits for another computer."]);
    assert!(waited.end.unwrap_err().to_string().contains("2 minutes"));
}

#[test]
fn a_check_that_runs_is_waited_for_beyond_2_minutes() {
    let answers = [
        vec![taken()],
        vec![running_on("studio"); 200],
        vec![answer_with_the_check(r#""state":"lost""#)],
    ]
    .concat();
    let server = ServerOfChecks::that_answers(Vec::new(), answers);

    let waited = waited_for_the_end(&server);

    assert_eq!(server.heard_until_now().len(), 202);
    assert_eq!(waited.end.unwrap_err().status(), 75);
}

#[test]
fn the_server_does_not_take_the_check() {
    for answer in [Answer::none(), Answer::of(503, "")] {
        let (waited, heard) = canceled_after(vec![answer; 3]);

        assert_eq!(heard, 3);
        assert_eq!(waited.said, [""; 0]);
        assert!(waited.end.unwrap_err().to_string().contains("3 tries"));
    }
}

#[test]
fn a_check_that_no_computer_finished() {
    let returned =
        |reason: &str| answer_with_the_check(&format!(r#""state":"returned","reason":"{reason}""#));
    let mut lines = Vec::new();
    for answer in [
        returned("no-closed-place"),
        returned("code-not-here"),
        returned("out-of-coffee"),
        answer_with_the_check(r#""state":"lost""#),
        answer_with_the_check(r#""state":"canceled""#),
        Answer::of(404, r#"{"error":{"code":"not-found"}}"#),
    ] {
        let server = ServerOfChecks::that_answers(Vec::new(), vec![taken(), answer]);

        let waited = waited_for_the_end(&server);

        let cause = waited.end.unwrap_err();
        assert_eq!(cause.status(), 75);
        assert_eq!(waited.pauses, [Duration::from_secs(5)]);
        assert_eq!(server.heard_until_now().len(), 2);
        lines.push(cause.to_string());
    }
    assert!(lines.iter().any(|line| line.contains("out-of-coffee")));
    lines.sort();
    lines.dedup();
    assert_eq!(lines.len(), 6);
}

#[test]
fn the_server_is_away_twice_for_less_than_10_minutes() {
    let away = || vec![Answer::of(503, ""); 119];
    let answers = [
        vec![taken()],
        away(),
        vec![running_on("studio")],
        away(),
        vec![ended_with("0", "all passed")],
    ]
    .concat();
    let server = ServerOfChecks::that_answers(Vec::new(), answers);

    let waited = waited_for_the_end(&server);

    assert_eq!(waited.end.unwrap().exit_status, Some(0));
    assert_eq!(server.heard_until_now().len(), 241);
}

#[test]
fn the_server_stays_away() {
    for answer in [Answer::none(), Answer::of(503, "")] {
        let (waited, heard) = canceled_after([vec![taken()], vec![answer; 121]].concat());

        assert_eq!(heard, 121);
        assert_eq!(
            waited.pauses.iter().sum::<Duration>(),
            Duration::from_secs(600)
        );
        let [line] = waited.said.try_into().unwrap();
        assert!(line.contains(CAN_GO_ON));
        assert!(waited.end.unwrap_err().to_string().contains("10 minutes"));
    }
}
