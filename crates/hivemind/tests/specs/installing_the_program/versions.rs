#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;

use crate::agent::write_a_program;
use crate::computer::{Computer, give};
use crate::installing_the_program::{NOTICES, Origin, notices_of, program_that_says};

fn installed_one_after_another(versions: &[&str]) -> Computer {
    let origin = Origin::of_each(["0.5.0", "0.6.0", "0.7.0"]);
    let computer = Computer::new();
    for version in versions {
        origin.installs(version, &computer);
    }
    computer
}

fn puts_the_folder_of(version: &str, computer: &Computer) {
    fs::create_dir_all(computer.folder_of(version)).unwrap();
    write_a_program(&computer.program_of(version), &program_that_says(version));
    fs::write(
        computer.folder_of(version).join(NOTICES),
        notices_of(version),
    )
    .unwrap();
}

#[test]
fn the_notices_of_an_earlier_version() {
    let computer = installed_one_after_another(&["0.5.0", "0.6.0"]);

    for version in ["0.5.0", "0.6.0"] {
        let notices = fs::read_to_string(computer.folder_of(version).join(NOTICES)).unwrap();
        assert_eq!(notices, notices_of(version));
    }
}

#[test]
fn three_versions_one_after_another() {
    let computer = installed_one_after_another(&["0.5.0", "0.6.0", "0.7.0"]);

    assert_eq!(computer.versions(), ["0.6.0", "0.7.0"]);
}

#[test]
fn a_newer_version_after_a_way_back() {
    let computer = installed_one_after_another(&["0.5.0", "0.6.0", "0.5.0", "0.7.0"]);

    assert_eq!(computer.versions(), ["0.5.0", "0.7.0"]);
}

#[test]
fn a_version_that_came_into_use_while_the_script_began() {
    let origin = Origin::of_each(["0.5.0", "0.6.0", "0.7.0"]);
    let computer = Computer::new();
    origin.installs("0.5.0", &computer);
    origin.installs("0.6.0", &computer);
    origin.write_the_program(
        "ln",
        &format!(
            "if [ ! -e \"$here/began\" ]; then
  : > \"$here/began\"
  rm '{place}'
  /bin/ln -s '{earlier}' '{place}'
fi
exec /bin/ln \"$@\"",
            place = computer.place().display(),
            earlier = computer.program_of("0.5.0").display()
        ),
    );

    let said = origin.installs("0.7.0", &computer).said();

    assert_eq!(computer.versions(), ["0.5.0", "0.7.0"]);
    assert!(said.contains("hivemind update 0.5.0"), "{said}");
}

#[test]
fn a_file_at_the_place() {
    let computer = Computer::new();
    for version in ["0.5.0", "0.6.0"] {
        puts_the_folder_of(version, &computer);
    }
    computer.has_the_program_of_an_earlier_release("0.4.0");

    let said = Origin::of("0.7.0").installs("0.7.0", &computer).said();

    assert_eq!(computer.version_at_the_place(), "hivemind 0.7.0\n");
    assert_eq!(computer.versions(), ["0.7.0"]);
    assert!(!said.contains("hivemind update"), "{said}");
}

#[test]
fn more_than_two_versions() {
    let computer = Computer::new();
    for version in ["0.4.8", "0.4.9", "0.5.0"] {
        puts_the_folder_of(version, &computer);
    }
    fs::create_dir(computer.folder_of_the_place()).unwrap();
    symlink(computer.program_of("0.5.0"), computer.place()).unwrap();

    Origin::of("0.6.0").installs("0.6.0", &computer);

    assert_eq!(computer.versions(), ["0.5.0", "0.6.0"]);
}

#[test]
fn the_version_in_use_is_damaged() {
    let origin = Origin::of_each(["0.5.0", "0.6.0"]);
    let computer = Computer::new();
    origin.installs("0.5.0", &computer);
    origin.installs("0.6.0", &computer);
    fs::remove_file(computer.program_of("0.6.0")).unwrap();

    origin.installs("0.6.0", &computer);

    assert_eq!(computer.version_at_the_place(), "hivemind 0.6.0\n");
    assert_eq!(computer.versions(), ["0.5.0", "0.6.0"]);
}

#[test]
fn a_version_that_cannot_be_deleted() {
    let computer = installed_one_after_another(&["0.5.0", "0.6.0"]);
    let folder = computer.folder_of("0.5.0");
    give(&folder, 0o500);

    let installed = Origin::of("0.7.0").tries_to_install("0.7.0", &computer);

    give(&folder, 0o755);
    let errors = installed.done().errors();
    assert!(errors.contains(folder.to_str().unwrap()), "{errors}");
    assert_eq!(computer.version_at_the_place(), "hivemind 0.7.0\n");
}

#[test]
fn with_and_without_a_version_before() {
    let origin = Origin::of_each(["0.5.0", "0.6.0"]);
    let computer = Computer::new();

    let first = origin.installs("0.5.0", &computer).said();
    let second = origin.installs("0.6.0", &computer).said();

    assert!(!first.contains("hivemind update"), "{first}");
    assert!(second.contains("hivemind update 0.5.0"), "{second}");
}
