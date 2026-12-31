#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::computer::{Computer, PROGRAM, text_of};
use crate::hook_of_claude_code::hook_command_of;
use crate::installing_the_program::{Origin, PATH_OF_THE_SYSTEM};
use crate::repository::{lines_of_the_readme, section_of_the_readme, text_of_the_file};
use crate::runs::{copy_of_hivemind_in, ran_with};

const INSTALLING: &str = "## Installing";
const ANOTHER_VERSION: &str = "### Installing another version";
const THE_PACKAGE: &str = "### Leaving the package of an earlier release on a Mac";
const OF_ANOTHER_BUILD: &str = "### When a hook names another build";
const TAKING_AWAY: &str = "### Taking the program away";
const FIRST: usize = 0;
const SECOND: usize = 1;
const THE_LINE_FOR_THE_HOOK: &str = "~/.local/bin/hivemind hook add\n";

struct Page {
    origin: Origin,
    computer: Computer,
}

impl Page {
    fn for_the(computer: Computer) -> Self {
        Self {
            origin: Origin::new(),
            computer,
        }
    }

    fn with_an_install_script() -> Self {
        let page = Self::for_the(Computer::new());
        let script = format!(
            "#!/bin/sh\n: > '{}'\n{}",
            page.origin.path("script-ran").display(),
            "# a line of the script\n".repeat(20)
        );
        fs::create_dir_all(page.served_script().parent().unwrap()).unwrap();
        fs::write(page.served_script(), script).unwrap();
        page
    }

    fn served_script(&self) -> PathBuf {
        self.origin.path("served/latest/download/install.sh")
    }

    fn loses_the_script(&self) {
        fs::remove_file(self.served_script()).unwrap();
    }

    fn breaks_the_script_off(&self) {
        let bytes = fs::read(self.served_script()).unwrap();
        let most = &bytes[..bytes.len() - 5];
        fs::write(
            self.served_script().with_file_name("install.sh.broken-off"),
            most,
        )
        .unwrap();
    }

    fn runs_with_the_path(&self, path: &str, lines: &str) -> Output {
        Command::new("sh")
            .args(["-c", lines])
            .env_clear()
            .env("HOME", self.computer.home())
            .env("TMPDIR", self.origin.path("temporary"))
            .env("PATH", path)
            .output()
            .unwrap()
    }

    fn runs(&self, lines: &str) -> Output {
        self.runs_with_the_path(&self.origin.path_for(&self.computer), lines)
    }
}

fn own_folder_in_local(computer: &Computer) -> PathBuf {
    computer.local().join("share/hivemind")
}

fn has_the_versions_installed(computer: &Computer, versions: &[&str]) {
    fs::create_dir_all(computer.folder_of_the_place()).unwrap();
    for version in versions {
        let folder = own_folder_in_local(computer).join("versions").join(version);
        fs::create_dir_all(&folder).unwrap();
        let program = copy_of_hivemind_in(&folder);
        fs::write(folder.join("THIRD-PARTY-NOTICES.txt"), "the notices").unwrap();
        if version == versions.last().unwrap() {
            symlink(program, computer.place()).unwrap();
        }
    }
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
fn the_lines_that_install_when_the_script_arrives_whole() {
    let page = Page::with_an_install_script();

    let ran = page.runs(&lines_of_the_readme(INSTALLING, FIRST));

    assert_eq!(ran.status.code(), Some(0), "{}", text_of(&ran));
    assert!(page.origin.path("script-ran").exists());
}

#[test]
fn a_download_that_fails() {
    let lines = lines_of_the_readme(INSTALLING, FIRST);
    for goes_wrong in [Page::loses_the_script, Page::breaks_the_script_off] {
        let page = Page::with_an_install_script();
        goes_wrong(&page);

        let ran = page.runs(&lines);

        assert!(!ran.status.success(), "{}", text_of(&ran));
        assert!(!page.origin.path("script-ran").exists());
    }
}

#[test]
fn what_the_section_says() {
    let readme = text_of_the_file("README.md");

    let installing = readme.find("\n## Installing\n").unwrap();
    let setting_up = readme.find("\n## Setting a computer up\n").unwrap();
    assert!(installing < setting_up);
    let lines = lines_of_the_readme(INSTALLING, FIRST);
    assert_eq!(lines.matches("https://").count(), 1);
    assert!(
        lines.contains(
            " https://github.com/Pleand-inc/hivemind/releases/latest/download/install.sh "
        )
    );
    assert_that_it_says(
        &section_of_the_readme(INSTALLING),
        &[
            "These lines install the newest release on macOS and on Linux",
            "A version up to `0.4.0` has no `hivemind update`: where one is installed, the lines above bring a newer version",
            "For one version write `releases/download/v0.5.0` in the place of `releases/latest/download`",
            "The program for macOS needs macOS 11.0 or a newer one",
            "the program for Linux needs the C library of Ubuntu 24.04 or a newer one",
            "There is no program for Windows",
            "`cargo build --release --locked` in a clone of this repository writes `target/release/hivemind`",
        ],
    );
}

#[test]
fn the_words_on_the_update() {
    assert_that_it_says(
        &section_of_the_readme(ANOTHER_VERSION),
        &[
            "`hivemind update` installs the newest release, and `hivemind update <version>` that version, such as `hivemind update 0.5.0`, also an older one",
            "The version that was in use before stays on the computer. `hivemind update` with its number puts it in use again without a download",
            "Nothing looks for a new version by itself",
            "A companion and a watcher that run go on with the version that they began with",
            "On a Mac `hivemind update` cannot install a release up to `0.4.0`",
        ],
    );
    let readme = text_of_the_file("README.md");
    let commands = readme
        .lines()
        .filter(|line| line.starts_with("| `hivemind update` | The person |"));
    assert_eq!(commands.count(), 1);
}

#[test]
fn the_words_on_the_signature() {
    assert_that_it_says(
        &section_of_the_readme(INSTALLING),
        &[
            "The program for macOS carries no signature of Apple and is not notarized, so macOS can block a copy that a browser downloaded",
            "The lines of this section download with `curl` and do not meet this",
        ],
    );
}

#[test]
fn the_words_on_the_package() {
    assert_that_it_says(
        &section_of_the_readme(THE_PACKAGE),
        &[
            "The releases up to `0.4.0` had a package for macOS",
            "Its program stays at `/usr/local/bin/hivemind` after an installation",
            "When the hook of Claude Code names that program, this line makes it name the new one",
            "when no session of Claude Code is open that began before, because such a session goes on calling it",
        ],
    );
    assert_eq!(
        [FIRST, SECOND].map(|block| lines_of_the_readme(THE_PACKAGE, block)),
        [
            THE_LINE_FOR_THE_HOOK,
            "sudo rm -r /usr/local/bin/hivemind /usr/local/share/doc/hivemind\n",
        ]
    );
}

#[test]
fn the_words_on_the_notices() {
    assert_that_it_says(
        &section_of_the_readme(INSTALLING),
        &[
            "`THIRD-PARTY-NOTICES.txt` holds the licences of the libraries in the program",
            "`~/.local/share/hivemind/versions/<version>`",
            "each release holds the file",
        ],
    );
}

#[test]
fn the_words_on_the_hook() {
    assert_that_it_says(
        &section_of_the_readme(OF_ANOTHER_BUILD),
        &["A hook that a build in another folder added goes on naming that build"],
    );
    assert_eq!(
        lines_of_the_readme(OF_ANOTHER_BUILD, FIRST),
        THE_LINE_FOR_THE_HOOK
    );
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
    let page = Page::for_the(Computer::new());
    let computer = &page.computer;
    has_the_versions_installed(computer, &["0.5.0"]);
    let build = page.origin.path("build");
    fs::create_dir(&build).unwrap();
    let of_the_build = copy_of_hivemind_in(&build);
    adds_its_hook(&of_the_build, computer);
    let before = format!("hook\t{}", of_the_build.display());
    assert_eq!(hook_shown_on(computer), before);

    let ran = page.runs_with_the_path(
        &format!(
            "{}:{}:{PATH_OF_THE_SYSTEM}",
            build.display(),
            computer.folder_of_the_place().display()
        ),
        &lines_of_the_readme(OF_ANOTHER_BUILD, FIRST),
    );

    assert_eq!(ran.status.code(), Some(0), "{}", text_of(&ran));
    let settings = computer.text_of_the_settings_of_claude_code();
    assert_eq!(settings.matches("\"command\":").count(), 2, "{settings}");
    let after = format!("hook\t{}", computer.place().display());
    assert_eq!(hook_shown_on(computer), after);
}

#[test]
fn the_lines_that_take_the_program_away() {
    let page = Page::for_the(Computer::with_the_key("a-key"));
    let computer = &page.computer;
    has_the_versions_installed(computer, &["0.5.0", "0.6.0"]);
    adds_its_hook(&computer.place(), computer);
    let key = fs::read(computer.key_file()).unwrap();

    let ran = page.runs_with_the_path(PATH_OF_THE_SYSTEM, &lines_of_the_readme(TAKING_AWAY, FIRST));

    assert_eq!(ran.status.code(), Some(0), "{}", text_of(&ran));
    assert_eq!(hook_shown_on(computer), "hook\tnone");
    assert!(!computer.place().is_symlink());
    assert!(!own_folder_in_local(computer).exists());
    assert_eq!(fs::read(computer.key_file()).unwrap(), key);
}

#[test]
fn a_hook_that_cannot_be_taken_out() {
    let page = Page::for_the(Computer::new());
    let computer = &page.computer;
    has_the_versions_installed(computer, &["0.5.0"]);
    computer.keeps_as_settings_of_claude_code("[]");
    let before = computer.files_in_local();

    let ran = page.runs(&lines_of_the_readme(TAKING_AWAY, FIRST));

    assert!(!ran.status.success());
    assert_eq!(computer.files_in_local(), before);
    assert_eq!(before.len(), 3);
}
