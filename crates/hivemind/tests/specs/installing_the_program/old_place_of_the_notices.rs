#![cfg(test)]

use std::fs;

use crate::computer::{Computer, give};
use crate::installing_the_program::{Origin, names_in};

const VERSION: &str = "0.5.0";

#[test]
fn the_notices_of_an_earlier_release_on_linux() {
    for holds_another_file in [false, true] {
        let computer = Computer::new();
        computer.has_the_program_of_an_earlier_release("0.4.0");
        let folder = computer.folder_of_the_notices();
        if holds_another_file {
            fs::write(folder.join("other"), "other").unwrap();
        }

        Origin::of(VERSION).installs(VERSION, &computer);

        if holds_another_file {
            assert_eq!(names_in(&folder), ["other"]);
        } else {
            assert_eq!(names_in(&computer.local().join("share/doc")), [""; 0]);
        }
    }
}

#[test]
fn notices_that_cannot_be_deleted() {
    let computer = Computer::new();
    computer.has_the_program_of_an_earlier_release("0.4.0");
    let folder = computer.folder_of_the_notices();
    give(&folder, 0o500);

    let installed = Origin::of(VERSION).tries_to_install(VERSION, &computer);

    give(&folder, 0o755);
    let errors = installed.done().errors();
    let notices = computer.place_of_the_notices();
    assert!(errors.contains(notices.to_str().unwrap()), "{errors}");
    assert_eq!(
        fs::read_link(computer.place()).unwrap(),
        computer.program_of(VERSION)
    );
}
