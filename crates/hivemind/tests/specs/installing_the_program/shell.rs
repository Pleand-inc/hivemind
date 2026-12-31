#![cfg(test)]

use std::fs;

use crate::agent::write_a_program;
use crate::computer::{Computer, text_of};
use crate::installing_the_program::{Origin, PATH_OF_THE_SYSTEM, names_in, program_that_says};

const VERSION: &str = "0.1.0";
const LINE_FOR_THE_SHELL: &str = r#"export PATH="$HOME/.local/bin:$PATH""#;
const FILES_OF_THE_SHELL: [&str; 3] = [".bashrc", ".profile", ".zshrc"];

fn said_with_the_path(origin: &Origin, computer: &Computer, path: &str) -> String {
    let programs = origin.path("programs");
    let installed = origin
        .installation_with(VERSION, computer)
        .env("PATH", format!("{}:{path}", programs.display()))
        .output()
        .unwrap();
    assert_eq!(installed.status.code(), Some(0), "{}", text_of(&installed));
    assert!(computer.place().is_file());
    String::from_utf8(installed.stdout).unwrap()
}

#[test]
fn the_shell_finds_it() {
    let origin = Origin::of(VERSION);
    let computer = Computer::new();

    let said = origin.installs(VERSION, &computer).said();

    for part in [VERSION, computer.place().to_str().unwrap()] {
        assert!(said.contains(part), "{said}");
    }
    assert!(!said.contains("PATH"), "{said}");
    assert_eq!(said.lines().count(), 1, "{said}");
}

#[test]
fn the_folder_is_not_in_path() {
    let computer = Computer::new();
    for file in FILES_OF_THE_SHELL {
        fs::write(computer.home().join(file), file).unwrap();
    }

    let said = said_with_the_path(&Origin::of(VERSION), &computer, PATH_OF_THE_SYSTEM);

    let folder = computer.folder_of_the_place();
    for part in [
        &format!("{} is not in PATH", folder.display()),
        "into the file that your shell reads at its start",
        LINE_FOR_THE_SHELL,
    ] {
        assert!(said.contains(part), "{said}");
    }
    for file in FILES_OF_THE_SHELL {
        let kept = fs::read_to_string(computer.home().join(file)).unwrap();
        assert_eq!(kept, file);
    }
    assert_eq!(
        names_in(computer.home()),
        [".bashrc", ".local", ".profile", ".zshrc"]
    );
}

#[test]
fn another_program_of_the_name() {
    let origin = Origin::of(VERSION);
    let computer = Computer::new();
    let tools = origin.path("tools");
    fs::create_dir(&tools).unwrap();
    let other = tools.join("hivemind");
    write_a_program(&other, &program_that_says("0.0.9"));
    let path = format!(
        "{}:{}:{PATH_OF_THE_SYSTEM}",
        tools.display(),
        computer.folder_of_the_place().display()
    );

    let said = said_with_the_path(&origin, &computer, &path);

    let last = said.lines().last().unwrap();
    assert!(last.contains("another program"), "{said}");
    assert!(last.ends_with(other.to_str().unwrap()), "{said}");
}
