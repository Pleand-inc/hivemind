#![cfg(test)]

use std::fs;
use std::process::{Child, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hivemind::key;
use nix::pty::openpty;

use crate::computer::{Computer, PROGRAM, text_of};

const WHAT_A_KEY_IS: &str = "1 to 4,096 characters of ASCII without a space";
const LONGEST_WAIT: Duration = Duration::from_secs(20);

fn output_before_the_longest_wait(mut started: Child) -> Output {
    let start = Instant::now();
    while started.try_wait().unwrap().is_none() {
        if start.elapsed() > LONGEST_WAIT {
            started.kill().unwrap();
            started.wait().unwrap();
            panic!("the command waits at the terminal");
        }
        thread::sleep(Duration::from_millis(20));
    }
    started.wait_with_output().unwrap()
}

#[test]
fn a_first_key_and_a_second() {
    let computer = Computer::new();
    for (input, key) in [("k-3f9a\n", "k-3f9a"), ("k-77b2", "k-77b2")] {
        let output = computer.set_key(input.as_bytes());

        assert_eq!(output.status.code(), Some(0));
        assert!(!text_of(&output).contains(key));
        assert_eq!(computer.key(), key);
    }
}

#[test]
fn a_line_end_of_two_characters_is_left_out() {
    assert_eq!(Computer::with_the_key("k-3f9a\r\n").key(), "k-3f9a");
}

#[test]
fn the_shortest_and_the_longest_key() {
    for key in ["!", &"~".repeat(4096)] {
        assert_eq!(Computer::with_the_key(key).key(), key);
        assert_eq!(Computer::with_the_key(&format!("{key}\r\n")).key(), key);
    }
}

#[test]
fn an_input_that_is_no_key() {
    let computer = Computer::with_the_key("k-3f9a");
    for input in [
        "",
        "\n",
        "a b",
        "a\nb",
        "é",
        &"a".repeat(4097),
        "k-77b2\n\n",
        "k-77b2\u{7f}",
    ] {
        let output = computer.set_key(input.as_bytes());

        assert_eq!(output.status.code(), Some(1), "{input:?}");
        assert!(text_of(&output).contains(WHAT_A_KEY_IS), "{input:?}");
        assert_eq!(computer.key(), "k-3f9a", "{input:?}");
    }
}

#[test]
fn a_key_with_a_mistake_in_it() {
    let output = Computer::new().set_key(b"k-77b2 k-91c4");

    assert_eq!(output.status.code(), Some(1));
    assert!(!text_of(&output).contains("k-77b2"));
    assert!(!text_of(&output).contains("k-91c4"));
}

#[test]
fn a_terminal() {
    let computer = Computer::with_the_key("k-3f9a");
    let terminal = openpty(None, None).unwrap();
    let started = computer
        .at_home(PROGRAM)
        .args(["key", "set"])
        .stdin(terminal.slave)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let output = output_before_the_longest_wait(started);

    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("| hivemind key set")
    );
    assert_eq!(computer.key(), "k-3f9a");
}

#[test]
fn a_key_as_an_argument() {
    let computer = Computer::with_the_key("k-3f9a");
    for argument in ["k-77b2", "--k-77b2"] {
        let output = computer
            .at_home(PROGRAM)
            .args(["key", "set", argument])
            .stdin(Stdio::null())
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(2));
        assert!(!text_of(&output).contains("k-77b2"));
        assert_eq!(computer.key(), "k-3f9a");
    }
}

#[test]
fn a_key_in_the_place_of_a_command_is_not_repeated() {
    let computer = Computer::new();
    for words in [vec!["k-77b2"], vec!["key", "k-77b2"]] {
        let output = computer.at_home(PROGRAM).args(words).output().unwrap();

        assert_eq!(output.status.code(), Some(2));
        assert!(!text_of(&output).contains("k-77b2"));
    }
}

#[test]
fn a_key_that_is_not_set_is_told_with_its_file() {
    let computer = Computer::new();

    let refusal = key::of_this_computer(&computer.own()).err().unwrap();

    assert!(
        refusal
            .to_string()
            .contains(computer.key_file().to_str().unwrap())
    );
}

#[test]
fn a_file_that_holds_no_key_is_named_and_not_repeated() {
    let computer = Computer::with_the_key("k-3f9a");
    fs::write(computer.key_file(), "k-77b2 k-91c4").unwrap();

    let refusal = key::of_this_computer(&computer.own())
        .err()
        .unwrap()
        .to_string();

    assert!(refusal.contains(computer.key_file().to_str().unwrap()));
    assert!(!refusal.contains("k-77b2"));
}

#[test]
fn a_home_that_names_no_folder_is_told() {
    for home in [None, Some("")] {
        let mut command = Computer::new().at_home(PROGRAM);
        command.args(["key", "set"]).stdin(Stdio::null());
        match home {
            Some(home) => command.env("HOME", home),
            None => command.env_remove("HOME"),
        };

        let output = command.output().unwrap();

        assert_eq!(output.status.code(), Some(1));
        assert!(text_of(&output).contains("HOME"));
    }
}
