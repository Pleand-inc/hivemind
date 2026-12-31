#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;

use crate::agent::write_a_program;
use crate::computer::{Computer, text_of};
use crate::installing_the_program::{Origin, program_that_says};
use crate::repository::text_of_the_file;

const VERSION: &str = "0.5.0";
const NOTICES_OF_THE_PACKAGE: &str = "/usr/local/share/doc/hivemind";

fn origin_with_a_folder_for_the_package() -> Origin {
    let origin = Origin::of(VERSION);
    fs::create_dir(origin.path("package")).unwrap();
    origin
}

#[test]
fn a_mac_with_the_program_of_the_package() {
    let origin = origin_with_a_folder_for_the_package();
    origin.is_asked_by_macos("26.0", "arm64");
    let of_the_package = origin.place_of_the_package();
    write_a_program(&of_the_package, &program_that_says("0.4.0"));
    let computer = Computer::new();
    computer.keeps_as_settings_of_claude_code("{}");

    for _ in 0..2 {
        let said = origin.installs(VERSION, &computer).said();

        let of_the_package = of_the_package.display();
        for part in [
            &format!("A package of an earlier release put another hivemind at {of_the_package}"),
            "When the hook of Claude Code names that one, make it name the new one:",
            &format!("\n  {} hook add\n", computer.place().display()),
            "When no session of Claude Code is open that began before, delete that one",
            &format!("\n  sudo rm -r {of_the_package} {NOTICES_OF_THE_PACKAGE}\n"),
        ] {
            assert!(said.contains(part), "{part}: {said}");
        }
    }
    assert_eq!(
        fs::read_to_string(&of_the_package).unwrap(),
        program_that_says("0.4.0")
    );
    assert_eq!(computer.text_of_the_settings_of_claude_code(), "{}");
    assert!(!origin.path("asked-of-sudo").exists());
}

#[test]
fn nothing_to_tell() {
    let cases: [fn(&Origin, &Computer); 3] = [
        |_, _| (),
        |origin, computer| symlink(computer.place(), origin.place_of_the_package()).unwrap(),
        |origin, _| {
            origin.is_asked_by("Linux", "arm64");
            write_a_program(&origin.place_of_the_package(), &program_that_says("0.4.0"));
        },
    ];
    for comes_to_be in cases {
        let origin = origin_with_a_folder_for_the_package();
        origin.is_asked_by_macos("26.0", "arm64");
        let computer = Computer::new();
        comes_to_be(&origin, &computer);

        let installed = origin.installs(VERSION, &computer);

        let output = text_of(&installed.output);
        assert!(!output.contains(NOTICES_OF_THE_PACKAGE), "{output}");
    }
}

#[test]
fn the_place_of_the_package_that_the_script_looks_at() {
    let script = text_of_the_file("release/install.sh");

    assert!(script.contains("\nprogram_of_a_package=/usr/local/bin/hivemind\n"));
}
