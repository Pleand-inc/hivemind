#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::agent::write_a_program;
use crate::computer::text_of;
use crate::releases::{PUBLISHING, step_of_the_release, writes_the_install_script_of};
use crate::repository::root;

const VERSION: &str = "0.1.0";
const FILES_OF_THE_JOBS_BEFORE: [&str; 4] = [
    "THIRD-PARTY-NOTICES.txt",
    "hivemind-linux-amd64.tar.gz",
    "hivemind-linux-arm64.tar.gz",
    "hivemind-macos.pkg",
];
const FILES_WITH_A_CHECKSUM: [&str; 8] = [
    "THIRD-PARTY-NOTICES.txt",
    "hivemind-0.1.0-linux-amd64.tar.gz",
    "hivemind-0.1.0-linux-arm64.tar.gz",
    "hivemind-0.1.0-macos.pkg",
    "hivemind-linux-amd64.tar.gz",
    "hivemind-linux-arm64.tar.gz",
    "hivemind-macos.pkg",
    "install.sh",
];

struct Published {
    folder: TempDir,
}

impl Published {
    fn new() -> Self {
        let published = Self {
            folder: TempDir::new().unwrap(),
        };
        let folder = published.folder.path();
        for below in ["release", "files", "programs", "temporary"] {
            fs::create_dir(folder.join(below)).unwrap();
        }
        fs::copy(
            root().join("release/install.sh"),
            folder.join("release/install.sh"),
        )
        .unwrap();
        for file in FILES_OF_THE_JOBS_BEFORE {
            fs::write(published.file(file), format!("the bytes of {file}")).unwrap();
        }
        write_a_program(
            &folder.join("programs/gh"),
            &format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n",
                folder.join("said-to-gh").display()
            ),
        );
        assert!(
            writes_the_install_script_of(VERSION, folder)
                .status
                .success()
        );
        for step in [
            "Give the package and the archives their second names",
            "Write the checksums",
            "Publish the release with its files",
        ] {
            published.does(step);
        }
        published
    }

    fn does(&self, step: &str) {
        let folder = self.folder.path();
        let output = step_of_the_release(PUBLISHING, step, folder)
            .env("VERSION", VERSION)
            .env("RUNNER_TEMP", folder.join("temporary"))
            .env("GITHUB_REPOSITORY", "Pleand-inc/hivemind")
            .env("GITHUB_SHA", "51226c8f")
            .env(
                "PATH",
                format!(
                    "{}:/usr/bin:/bin:/usr/sbin:/sbin",
                    folder.join("programs").display()
                ),
            )
            .output()
            .unwrap();
        assert!(output.status.success(), "{step}: {}", text_of(&output));
    }

    fn file(&self, name: &str) -> PathBuf {
        self.folder.path().join("files").join(name)
    }

    fn compares_the_checksums(&self) -> Output {
        Command::new("shasum")
            .args(["--algorithm", "256", "--check", "SHA256SUMS"])
            .current_dir(self.folder.path().join("files"))
            .output()
            .unwrap()
    }
}

#[test]
fn the_files_of_a_release() {
    let published = Published::new();

    let said = fs::read_to_string(published.folder.path().join("said-to-gh")).unwrap();

    let words: Vec<_> = said.lines().collect();
    let last_option = words.iter().position(|word| *word == "--latest").unwrap();
    assert_eq!(words[..3], ["release", "create", "v0.1.0"]);
    let mut files = words[last_option + 1..].to_vec();
    files.sort_unstable();
    let mut expected = [&FILES_WITH_A_CHECKSUM[..], &["SHA256SUMS"]].concat();
    expected.sort_unstable();
    assert_eq!(files, expected);
    for file in files {
        assert!(published.file(file).is_file(), "{file}");
    }
}

#[test]
fn the_two_names_of_a_file() {
    let published = Published::new();

    for kind in ["macos.pkg", "linux-amd64.tar.gz", "linux-arm64.tar.gz"] {
        let bytes = [
            format!("hivemind-{kind}"),
            format!("hivemind-{VERSION}-{kind}"),
        ]
        .map(|name| fs::read_to_string(published.file(&name)).unwrap());

        assert_eq!(
            bytes,
            [(); 2].map(|()| format!("the bytes of hivemind-{kind}"))
        );
    }
}

#[test]
fn the_files_as_they_were_released() {
    let published = Published::new();

    let compared = published.compares_the_checksums();

    assert_eq!(compared.status.code(), Some(0));
    let said = String::from_utf8(compared.stdout).unwrap();
    let mut lines: Vec<_> = said.lines().collect();
    lines.sort_unstable();
    assert_eq!(
        lines,
        FILES_WITH_A_CHECKSUM.map(|name| format!("{name}: OK"))
    );
}

#[test]
fn a_file_with_another_byte() {
    let published = Published::new();

    for name in FILES_WITH_A_CHECKSUM {
        let file = published.file(name);
        let released = fs::read(&file).unwrap();
        let mut changed = released.clone();
        changed[0] ^= 1;
        fs::write(&file, changed).unwrap();

        let compared = published.compares_the_checksums();

        assert_eq!(compared.status.code(), Some(1), "{name}");
        let said = text_of(&compared);
        assert!(said.contains(&format!("{name}: FAILED")), "{said}");
        fs::write(&file, released).unwrap();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn what_an_archive_holds() {
    use crate::computer::mode_of;

    let folder = TempDir::new().unwrap();
    let folder = folder.path();
    for below in ["target/release", "notices"] {
        fs::create_dir_all(folder.join(below)).unwrap();
    }
    let built = folder.join("target/release/hivemind");
    write_a_program(&built, "#!/bin/sh\necho 'hivemind 0.1.0'\n");
    let notices = "the notices of 0.1.0";
    fs::write(folder.join("notices/THIRD-PARTY-NOTICES.txt"), notices).unwrap();
    let does = |step: &str, version: &str| {
        step_of_the_release("linux-amd64", step, folder)
            .env("ARCHIVE", "hivemind-linux-amd64.tar.gz")
            .env("VERSION", version)
            .output()
            .unwrap()
    };

    let packed = does("Pack the program with the notices", VERSION);
    let tried = does("Start the program of the archive", VERSION);

    assert!(packed.status.success(), "{}", text_of(&packed));
    assert!(tried.status.success(), "{}", text_of(&tried));
    let unpacked = folder.join("unpacked");
    assert_eq!(fs::read_dir(&unpacked).unwrap().count(), 2);
    assert_eq!(mode_of(&unpacked.join("hivemind")), 0o755);
    assert_eq!(
        fs::read(unpacked.join("hivemind")).unwrap(),
        fs::read(built).unwrap()
    );
    assert_eq!(
        fs::read_to_string(unpacked.join("THIRD-PARTY-NOTICES.txt")).unwrap(),
        notices
    );
    fs::remove_dir_all(unpacked).unwrap();
    let of_another_version = does("Start the program of the archive", "0.2.0");
    assert!(!of_another_version.status.success());
}
