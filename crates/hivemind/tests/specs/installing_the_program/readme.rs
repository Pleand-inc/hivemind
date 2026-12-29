#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use crate::computer::{Computer, PROGRAM, text_of};
use crate::hook_of_claude_code::hook_command_of;
use crate::installing_the_program::{Origin, PATH_OF_THE_SYSTEM, SUMS};
use crate::repository::{lines_of_the_readme, section_of_the_readme, text_of_the_file};
use crate::runs::{copy_of_hivemind_in, ran_with};

const PACKAGE: &str = "hivemind-macos.pkg";
const ON_MACOS: &str = "### Installing on macOS";
const ON_LINUX: &str = "### Installing on Linux";
const OF_ANOTHER_BUILD: &str = "### When a hook names another build";
const TAKING_AWAY: &str = "### Taking the program away";
const FIRST: usize = 0;
const SECOND: usize = 1;

struct Page {
    origin: Origin,
    computer: Computer,
}

impl Page {
    fn new() -> Self {
        let page = Self {
            origin: Origin::new(),
            computer: Computer::new(),
        };
        let latest = page.origin.path("served/latest/download");
        fs::create_dir_all(&latest).unwrap();
        fs::write(latest.join(PACKAGE), "the package").unwrap();
        let sums = Command::new("shasum")
            .args(["--algorithm", "256", PACKAGE])
            .current_dir(&latest)
            .output()
            .unwrap();
        let of_another_file = format!("{}  install.sh\n", "0".repeat(64));
        fs::write(
            latest.join(SUMS),
            [of_another_file.as_bytes(), &sums.stdout].concat(),
        )
        .unwrap();
        let script = format!(
            "#!/bin/sh\n: > '{}'\n{}",
            page.origin.path("script-ran").display(),
            "# a line of the script\n".repeat(20)
        );
        fs::write(latest.join("install.sh"), script).unwrap();
        page.origin.write_the_program("sudo", r#"exec "$@""#);
        page.origin.write_the_program(
            "installer",
            r#"cat "$2" > "$here/package"; echo "$*" > "$here/installer-ran""#,
        );
        page
    }

    fn runs(&self, lines: &str) -> Output {
        Command::new("sh")
            .args(["-c", lines])
            .env_clear()
            .env("HOME", self.computer.home())
            .env("TMPDIR", self.origin.path("temporary"))
            .env("PATH", self.origin.path_for(&self.computer))
            .output()
            .unwrap()
    }

    fn loses(&self, file: &str) {
        fs::remove_file(self.origin.path("served/latest/download").join(file)).unwrap();
    }

    fn breaks_off(&self, file: &str) {
        let served = self.origin.path("served/latest/download").join(file);
        let bytes = fs::read(&served).unwrap();
        let most = &bytes[..bytes.len() - 5];
        fs::write(served.with_file_name(format!("{file}.broken-off")), most).unwrap();
    }

    fn assert_that_nothing_ran(&self) {
        for mark in ["installer-ran", "script-ran"] {
            assert!(!self.origin.path(mark).exists(), "{mark}");
        }
    }
}

fn installed_program_on(computer: &Computer) {
    fs::create_dir_all(computer.folder_of_the_place()).unwrap();
    copy_of_hivemind_in(&computer.folder_of_the_place());
    fs::create_dir_all(computer.folder_of_the_notices()).unwrap();
    fs::write(computer.place_of_the_notices(), "the notices").unwrap();
}

fn adds_its_hook(hivemind: &Path, computer: &Computer) {
    let added = ran_with(&mut hook_command_of(hivemind, computer, "add"));
    assert_eq!(added.status, Some(0), "{}", added.errors());
}

fn hook_shown_on(computer: &Computer) -> String {
    let shown = ran_with(&mut hook_command_of(Path::new(PROGRAM), computer, "show"));
    shown.output.lines().next().unwrap().to_owned()
}

fn assert_that_it_says(section: &str, statements: &[&str]) {
    let words = section.split_whitespace().collect::<Vec<_>>().join(" ");
    for statement in statements {
        assert!(words.contains(statement), "{statement}");
    }
}

#[test]
fn the_lines_that_install_when_each_file_arrives_whole() {
    let page = Page::new();
    let on_macos = page.runs(&lines_of_the_readme(ON_MACOS, FIRST));
    assert_eq!(on_macos.status.code(), Some(0), "{}", text_of(&on_macos));
    assert_eq!(
        fs::read_to_string(page.origin.path("installer-ran")).unwrap(),
        "-pkg hivemind-macos.pkg -target /\n"
    );
    assert_eq!(
        fs::read_to_string(page.origin.path("package")).unwrap(),
        "the package"
    );
    assert!(!page.origin.path("script-ran").exists());

    let on_linux = page.runs(&lines_of_the_readme(ON_LINUX, FIRST));

    assert_eq!(on_linux.status.code(), Some(0), "{}", text_of(&on_linux));
    assert!(page.origin.path("script-ran").exists());
}

#[test]
fn a_package_that_differs_from_its_checksum() {
    let page = Page::new();
    let package = page.origin.path("served/latest/download").join(PACKAGE);
    fs::write(package, "the packagf").unwrap();

    let ran = page.runs(&lines_of_the_readme(ON_MACOS, FIRST));

    assert!(!ran.status.success());
    page.assert_that_nothing_ran();
}

#[test]
fn a_download_that_fails() {
    for (heading, file) in [
        (ON_MACOS, PACKAGE),
        (ON_MACOS, SUMS),
        (ON_LINUX, "install.sh"),
    ] {
        let lines = lines_of_the_readme(heading, FIRST);
        let fails: fn(&Page, &str) = Page::loses;
        for goes_wrong in [fails, Page::breaks_off] {
            let page = Page::new();
            goes_wrong(&page, file);

            let ran = page.runs(&lines);

            assert!(!ran.status.success(), "{file}");
            page.assert_that_nothing_ran();
        }
    }
}

#[test]
fn what_the_section_says() {
    let readme = text_of_the_file("README.md");
    let section = section_of_the_readme("## Installing");

    let installing = readme.find("\n## Installing\n").unwrap();
    let setting_up = readme.find("\n## Setting a computer up\n").unwrap();
    assert!(installing < setting_up);
    for (heading, files) in [
        (ON_MACOS, &[PACKAGE, SUMS][..]),
        (ON_LINUX, &["install.sh"]),
    ] {
        let lines = lines_of_the_readme(heading, FIRST);
        assert_eq!(lines.matches("https://").count(), files.len());
        for file in files {
            let address =
                format!(" https://github.com/Pleand-inc/hivemind/releases/latest/download/{file} ");
            assert!(lines.contains(&address), "{address}");
        }
    }
    assert_that_it_says(
        &section,
        &[
            "The same lines bring a newer version",
            "releases/download/v0.1.0",
            "The program needs macOS 11.0 or a newer one",
            "The program needs the C library of Ubuntu 24.04 or a newer one",
            "There is no program for Windows",
            "`cargo build --release --locked` in a clone of this repository writes `target/release/hivemind`",
        ],
    );
}

#[test]
fn the_words_on_the_block() {
    assert_that_it_says(
        &section_of_the_readme(ON_MACOS),
        &[
            "carries no signature of Apple and is not notarized",
            "macOS does not open it the first time when a browser downloaded it",
            "After you tried to open it, go to the System Settings, open Privacy & Security, and press Open Anyway",
            "download with `curl` and do not meet this",
        ],
    );
}

#[test]
fn the_words_on_the_notices() {
    assert_that_it_says(
        &section_of_the_readme("## Installing"),
        &[
            "`THIRD-PARTY-NOTICES.txt` holds the licences of the libraries in the program",
            "`/usr/local/share/doc/hivemind` on macOS",
            "`~/.local/share/doc/hivemind` on Linux",
            "each release holds the file",
        ],
    );
}

#[test]
fn the_words_on_the_hook() {
    let section = section_of_the_readme(OF_ANOTHER_BUILD);

    assert_that_it_says(
        &section,
        &["A hook that a build in another folder added goes on naming that build"],
    );
    for (block, line) in [
        (FIRST, "/usr/local/bin/hivemind hook add\n"),
        (SECOND, "~/.local/bin/hivemind hook add\n"),
    ] {
        assert_eq!(lines_of_the_readme(OF_ANOTHER_BUILD, block), line);
    }
}

#[test]
fn the_words_on_the_folder_that_stays() {
    assert_that_it_says(
        &section_of_the_readme(TAKING_AWAY),
        &["The folder `~/.hivemind` stays, with the settings, the key and the records in it"],
    );
}

#[test]
fn the_line_for_a_hook_of_another_build() {
    let page = Page::new();
    let computer = &page.computer;
    installed_program_on(computer);
    let build = page.origin.path("build");
    fs::create_dir(&build).unwrap();
    let of_the_build = copy_of_hivemind_in(&build);
    adds_its_hook(&of_the_build, computer);
    let before = format!("hook\t{}", of_the_build.display());
    assert_eq!(hook_shown_on(computer), before);

    let line = lines_of_the_readme(OF_ANOTHER_BUILD, SECOND);
    let ran = Command::new("sh")
        .args(["-c", &line])
        .env_clear()
        .env("HOME", computer.home())
        .env(
            "PATH",
            format!(
                "{}:{}:{PATH_OF_THE_SYSTEM}",
                build.display(),
                computer.folder_of_the_place().display()
            ),
        )
        .output()
        .unwrap();

    assert_eq!(ran.status.code(), Some(0), "{}", text_of(&ran));
    let settings = computer.text_of_the_settings_of_claude_code();
    assert_eq!(settings.matches("\"command\":").count(), 2, "{settings}");
    let after = format!("hook\t{}", computer.place().display());
    assert_eq!(hook_shown_on(computer), after);
}

#[test]
fn the_lines_that_take_the_program_away() {
    let page = Page::new();
    let computer = Computer::with_the_key("a-key");
    installed_program_on(&computer);
    adds_its_hook(&computer.place(), &computer);
    let key = fs::read(computer.key_file()).unwrap();
    let page = Page { computer, ..page };

    let ran = page.runs(&lines_of_the_readme(TAKING_AWAY, SECOND));

    let computer = &page.computer;
    assert_eq!(ran.status.code(), Some(0), "{}", text_of(&ran));
    assert_eq!(hook_shown_on(computer), "hook\tnone");
    assert!(!computer.place().exists());
    assert!(!computer.folder_of_the_notices().exists());
    assert_eq!(fs::read(computer.key_file()).unwrap(), key);
}

#[test]
fn a_hook_that_cannot_be_taken_out() {
    let page = Page::new();
    let computer = &page.computer;
    installed_program_on(computer);
    computer.keeps_as_settings_of_claude_code("[]");
    let before = computer.files_in_local();

    let ran = page.runs(&lines_of_the_readme(TAKING_AWAY, SECOND));

    assert!(!ran.status.success());
    assert_eq!(computer.files_in_local(), before);
    assert_eq!(before.len(), 2);
}
