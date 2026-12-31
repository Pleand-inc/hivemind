#![cfg(test)]

use std::fs;

use crate::agent::write_a_program;
use crate::computer::Computer;
use crate::installing_the_program::{
    AMD64, NOTICES, Origin, names_in, notices_of, program_in, program_that_says,
};

const EARLIER: &str = "0.5.0";
const LATER: &str = "0.6.0";

fn installed_both() -> (Origin, Computer) {
    let origin = Origin::of_each([EARLIER, LATER]);
    let computer = Computer::new();
    origin.installs(EARLIER, &computer);
    origin.installs(LATER, &computer);
    origin.forgets_what_was_asked();
    (origin, computer)
}

#[test]
fn the_version_before() {
    let (origin, computer) = installed_both();
    fs::remove_file(origin.served(EARLIER, AMD64)).unwrap();

    origin.installs(EARLIER, &computer);

    assert_eq!(origin.asked(), "");
    assert_eq!(computer.version_at_the_place(), "hivemind 0.5.0\n");
    assert_eq!(computer.versions(), [EARLIER, LATER]);
}

#[test]
fn a_version_that_is_not_whole() {
    let damages: [fn(&Computer); 3] = [
        |computer| write_a_program(&computer.program_of(EARLIER), "#!/bin/sh\nexit 1"),
        |computer| write_a_program(&computer.program_of(EARLIER), &program_that_says("0.4.9")),
        |computer| fs::remove_file(computer.folder_of(EARLIER).join(NOTICES)).unwrap(),
    ];
    for damage in damages {
        let (origin, computer) = installed_both();
        damage(&computer);

        origin.installs(EARLIER, &computer);

        let folder = computer.folder_of(EARLIER);
        assert_eq!(names_in(&folder), [NOTICES, "hivemind"]);
        assert_eq!(
            fs::read(computer.program_of(EARLIER)).unwrap(),
            program_in(&origin.served(EARLIER, AMD64))
        );
        assert_eq!(
            fs::read_to_string(folder.join(NOTICES)).unwrap(),
            notices_of(EARLIER)
        );
        assert_eq!(computer.version_at_the_place(), "hivemind 0.5.0\n");
    }
}

#[test]
fn the_same_version_again() {
    let (origin, computer) = installed_both();
    let before = computer.local_as_it_is();

    let said = origin.installs(LATER, &computer).said();

    assert!(said.contains("hivemind 0.6.0 is in use already"), "{said}");
    assert_eq!(origin.asked(), "");
    assert_eq!(computer.local_as_it_is(), before);
}
