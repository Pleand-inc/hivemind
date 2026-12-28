#![cfg(test)]

use std::fs;
use std::thread;

use crate::computer::{Computer, PROGRAM, give, mode_of, output_with};

#[test]
fn a_computer_without_the_folder() {
    for umask in ["000", "777"] {
        let computer = Computer::new();
        let output = output_with(
            computer.at_home("/bin/sh").args([
                "-c",
                "umask \"$1\"; exec \"$0\" key set",
                PROGRAM,
                umask,
            ]),
            b"k-3f9a",
        );

        assert_eq!(output.status.code(), Some(0), "{umask}");
        assert_eq!(mode_of(&computer.folder()), 0o700, "{umask}");
        assert_eq!(mode_of(&computer.key_file()), 0o600, "{umask}");
        assert_eq!(computer.key(), "k-3f9a", "{umask}");
    }
}

#[test]
fn a_folder_that_the_person_made() {
    let computer = Computer::new();
    fs::create_dir(computer.folder()).unwrap();
    for key in ["k-3f9a", "k-77b2"] {
        give(&computer.folder(), 0o755);

        assert_eq!(computer.set_key(key.as_bytes()).status.code(), Some(0));

        assert_eq!(mode_of(&computer.folder()), 0o700);
    }
}

#[test]
fn a_folder_in_the_folder_is_made_for_the_person_alone_with_the_one_around_it() {
    let computer = Computer::new();
    let works = computer.own().folder("works");
    works.write("one.json", b"{}").unwrap();
    give(&computer.folder(), 0o755);
    give(&computer.folder().join("works"), 0o755);

    works.write("two.json", b"[]").unwrap();

    assert_eq!(mode_of(&computer.folder()), 0o700);
    assert_eq!(mode_of(&computer.folder().join("works")), 0o700);
    assert_eq!(mode_of(&works.file("two.json")), 0o600);
    assert_eq!(fs::read(works.file("one.json")).unwrap(), b"{}");
    assert_eq!(fs::read(works.file("two.json")).unwrap(), b"[]");
}

#[test]
fn what_a_stopped_run_left_is_replaced() {
    let computer = Computer::with_the_key("k-3f9a");
    let left = computer.folder().join("key.new");
    fs::write(&left, "k-9").unwrap();
    give(&left, 0o000);

    assert_eq!(computer.set_key(b"k-77b2").status.code(), Some(0));

    assert_eq!(computer.key(), "k-77b2");
    assert!(!left.exists());
}

#[test]
fn a_file_in_the_place_of_the_folder_is_named_and_stays() {
    let computer = Computer::new();
    fs::write(computer.folder(), "a note").unwrap();
    give(&computer.folder(), 0o644);

    let failure = computer.own().write("key", b"k-3f9a").unwrap_err();

    assert!(
        failure
            .to_string()
            .contains(computer.folder().to_str().unwrap())
    );
    assert_eq!(mode_of(&computer.folder()), 0o644);
    assert_eq!(fs::read(computer.folder()).unwrap(), b"a note");
}

#[test]
fn two_writes_at_once_leave_one_of_the_two_whole() {
    let computer = Computer::new();
    let texts = ["a", "b", "c", "d"].map(|letter| letter.repeat(100_000));
    thread::scope(|scope| {
        for text in &texts {
            let own = computer.own();
            scope.spawn(move || {
                for _ in 0..10 {
                    own.write("key", text.as_bytes()).unwrap();
                }
            });
        }
    });

    assert!(texts.contains(&fs::read_to_string(computer.key_file()).unwrap()));
}
