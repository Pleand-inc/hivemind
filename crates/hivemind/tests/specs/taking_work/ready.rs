#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::runs::{Ran, computer_of, ran_on};
use crate::server::{Reply, TestServer};
use crate::work::{ANOTHER_WORK, W};

fn change_the_settings_of(computer: &Computer, from: &str, to: &str) {
    let file = computer.settings_file();
    let settings = fs::read_to_string(&file).unwrap();
    assert!(settings.contains(from));
    fs::write(&file, settings.replace(from, to)).unwrap();
}

fn ran_without_a_request(prepare: impl FnOnce(&Computer) -> PathBuf) -> (Ran, PathBuf) {
    let server = TestServer::with(vec![Reply::with_w(), Reply::taken()]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let at_fault = prepare(&computer);

    let ran = ran_on(&computer);

    assert_eq!(server.seen().connections, 0, "{}", at_fault.display());
    assert_eq!(agent.works_started(), [""; 0], "{}", at_fault.display());
    assert_eq!(ran.status, Some(1), "{}", at_fault.display());
    assert_eq!(ran.output, "", "{}", at_fault.display());
    (ran, at_fault)
}

fn assert_refused_with_its_name(prepare: impl FnOnce(&Computer) -> PathBuf) {
    let (ran, at_fault) = ran_without_a_request(prepare);
    let errors = ran.errors();
    assert!(errors.contains(at_fault.to_str().unwrap()), "{errors}");
}

#[test]
fn the_taking_was_never_turned_on() {
    for (from, to) in [
        (r#""take":true,"#, ""),
        (r#""take":true"#, r#""take":false"#),
    ] {
        let (ran, settings) = ran_without_a_request(|computer| {
            change_the_settings_of(computer, from, to);
            computer.settings_file()
        });

        assert!(ran.errors().contains("\"take\""), "{to}");
        assert!(ran.errors().contains(settings.to_str().unwrap()), "{to}");
    }
}

#[test]
fn the_taking_was_turned_off_after_a_step_was_not_told() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::of(500, "")]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(1));
    change_the_settings_of(&computer, r#""take":true"#, r#""take":false"#);

    assert_eq!(ran_on(&computer).status, Some(1));

    assert_eq!(server.seen().connections, 2);
}

#[test]
fn there_is_no_settings_file() {
    assert_refused_with_its_name(|computer| {
        fs::remove_file(computer.settings_file()).unwrap();
        computer.settings_file()
    });
}

#[test]
fn the_folder_of_the_settings_does_not_exist() {
    assert_refused_with_its_name(|computer| {
        let gone = computer.home().join("gone");
        change_the_settings_of(
            computer,
            &format!("{:?}", computer.settings().folder),
            &format!("{gone:?}"),
        );
        gone
    });
}

#[test]
fn the_folder_of_the_settings_is_a_file() {
    assert_refused_with_its_name(|computer| {
        let file = computer.home().join("file");
        fs::write(&file, "").unwrap();
        change_the_settings_of(
            computer,
            &format!("{:?}", computer.settings().folder),
            &format!("{file:?}"),
        );
        file
    });
}

#[test]
fn no_key_is_set() {
    assert_refused_with_its_name(|computer| {
        fs::remove_file(computer.key_file()).unwrap();
        computer.key_file()
    });
}

#[test]
fn the_record_of_an_earlier_work_is_broken() {
    assert_refused_with_its_name(|computer| {
        computer.took(ANOTHER_WORK, "Write the page");
        fs::write(computer.record_file(W), "{").unwrap();
        computer.record_file(W)
    });
}

#[test]
fn the_place_of_the_records_is_a_file() {
    assert_refused_with_its_name(|computer| {
        let works = computer.folder().join("works");
        fs::write(&works, "").unwrap();
        works
    });
}

#[test]
fn a_file_that_no_run_wrote_is_no_record() {
    let server = TestServer::with(vec![Reply::with_w(), Reply::taken()]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let works = computer.folder().join("works");
    fs::create_dir(&works).unwrap();
    for name in ["notes.json", ".DS_Store"] {
        fs::write(works.join(name), "{").unwrap();
    }

    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(agent.works_started(), [W]);
}
