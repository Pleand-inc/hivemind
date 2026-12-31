#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;

use crate::agent::write_a_program;
use crate::computer::Computer;
use crate::installing_the_program::{Origin, names_in, program_that_says};

const VERSION: &str = "0.2.0";

#[test]
fn a_link_at_the_place() {
    let origin = Origin::of(VERSION);
    let computer = Computer::new();
    let build = origin.path("hivemind");
    write_a_program(&build, &program_that_says("0.1.0"));
    fs::create_dir_all(computer.folder_of_the_place()).unwrap();
    symlink(&build, computer.place()).unwrap();

    origin.installs(VERSION, &computer);

    assert_eq!(
        fs::read_link(computer.place()).unwrap(),
        computer.program_of(VERSION)
    );
    assert_eq!(computer.version_at_the_place(), "hivemind 0.2.0\n");
    assert_eq!(
        fs::read_to_string(build).unwrap(),
        program_that_says("0.1.0")
    );
}

#[test]
fn a_folder_of_that_name() {
    for is_a_link in [false, true] {
        let origin = Origin::of(VERSION);
        let computer = Computer::new();
        let place = computer.place();
        fs::create_dir_all(computer.folder_of_the_place()).unwrap();
        let folder = if is_a_link {
            let folder = origin.path("folder");
            symlink(&folder, &place).unwrap();
            folder
        } else {
            place.clone()
        };
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("kept"), "kept").unwrap();

        let refusal = origin.tries_to_install(VERSION, &computer).refusal();

        let expected = format!("a folder stands at {}", place.display());
        assert!(refusal.contains(&expected), "{refusal}");
        assert_eq!(names_in(&folder), ["kept"]);
        assert!(!computer.own_folder_of_the_program().exists());
        assert_eq!(place.is_symlink(), is_a_link);
    }
}
