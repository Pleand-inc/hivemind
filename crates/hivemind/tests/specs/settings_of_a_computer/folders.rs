#![cfg(test)]

use std::fs;
use std::path::Path;
use std::thread;

use crate::agent::TestAgent;
use crate::companions::{OpenSession, variables_of_a_hook};
use crate::computer::{Computer, PROGRAM, give, mode_of, output_with};
use crate::processes::LONGEST_WAIT;
use crate::runs::{computer_of, ran_on, ran_with, run_through_a_shell, settings_with, shell_on};
use crate::server::{Reply, TestServer, told_a_session_of};
use crate::session::Session;
use crate::work::W;

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort_unstable();
    names
}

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
        let server = TestServer::that_gives_w();
        let agent = TestAgent::that_starts_a_session();
        let settings = settings_with(
            &server.address(),
            &[agent.program().to_str().unwrap()],
            agent.folder(),
        );
        fs::write(computer.settings_file(), settings).unwrap();
        let computer = computer.whose_list_is(&agent.program_of_the_list());

        let ran = ran_with(&mut run_through_a_shell(
            &computer,
            &format!(r#"umask {umask}; exec "$0" "$@""#),
        ));

        assert_eq!(ran.status, Some(0), "{umask}: {}", ran.errors());
        let works = computer.folder().join("works");
        assert_eq!(mode_of(&computer.folder()), 0o700, "{umask}");
        assert_eq!(mode_of(&works), 0o700, "{umask}");
        assert_eq!(names_in(&works), [format!("{W}.json")], "{umask}");
        let watchers = computer.folder_of_the_watchers();
        assert_eq!(mode_of(&watchers), 0o700, "{umask}");
        assert_eq!(names_in(&watchers), [format!("{W}.lock")], "{umask}");
        assert_eq!(
            names_in(&computer.folder()),
            [
                "key",
                "lock",
                "sessions",
                "settings.json",
                "telling.lock",
                "works"
            ],
            "{umask}"
        );
        for file in [
            computer.key_file(),
            computer.folder().join("lock"),
            computer.folder().join("telling.lock"),
            computer.lock_of_the_watcher_of(W),
            computer.record_file(W),
        ] {
            assert_eq!(mode_of(&file), 0o600, "{umask}: {}", file.display());
        }
    }
}

#[test]
fn what_an_open_session_leaves() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    session.server.gets(Reply::with_w());
    let open = OpenSession::new();
    let lock = computer.lock_of_the_companion_of(&open.process);
    let mut hook = shell_on(computer, &format!("umask 000; exec '{PROGRAM}' hook run"));

    let hook = ran_with(hook.envs(variables_of_a_hook(&open.process)));

    assert_eq!(hook.status, Some(0), "{}", hook.errors());
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    computer.waits_for_the_end_of_the_round();
    for folder in [
        computer.folder(),
        computer.folder().join("works"),
        computer.folder_of_the_companions(),
        computer.folder_of_the_watchers(),
    ] {
        assert_eq!(mode_of(&folder), 0o700, "{}", folder.display());
    }
    for file in [
        computer.key_file(),
        computer.folder().join("lock"),
        computer.folder().join("telling.lock"),
        computer.file_of_the_last_round(),
        computer.record_file(W),
        computer.lock_of_the_watcher_of(W),
        lock,
    ] {
        assert_eq!(mode_of(&file), 0o600, "{}", file.display());
    }
    assert_eq!(
        names_in(&computer.folder()),
        [
            "companions",
            "key",
            "lock",
            "round.json",
            "sessions",
            "settings.json",
            "telling.lock",
            "works"
        ]
    );
}

#[test]
fn a_folder_that_the_person_opened_to_others_before_a_run() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    give(&computer.folder(), 0o755);

    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(mode_of(&computer.folder()), 0o700);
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
