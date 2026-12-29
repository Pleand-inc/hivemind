#![cfg(test)]

use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::agent::write_a_program;
use crate::computer::{give, mode_of, text_of};
use crate::installing_the_program::{NOTICES, notices_of, program_that_says};
use crate::repository::root;

const VERSION: &str = "0.2.0";
const FOLDERS: [&str; 4] = [
    "usr/local",
    "usr/local/bin",
    "usr/local/share",
    "usr/local/share/doc",
];
const FOLDER_OF_THE_NOTICES: &str = "usr/local/share/doc/hivemind";

struct Volume {
    folder: TempDir,
}

impl Volume {
    fn new() -> Self {
        let volume = Self {
            folder: TempDir::new().unwrap(),
        };
        for below in ["package", "programs", "volume/usr"] {
            fs::create_dir_all(volume.folder.path().join(below)).unwrap();
        }
        let package = volume.folder.path().join("package");
        let last_step = root().join("release/macos/postinstall");
        fs::copy(last_step, package.join("postinstall")).unwrap();
        write_a_program(&package.join("hivemind"), &program_that_says(VERSION));
        fs::write(package.join(NOTICES), notices_of(VERSION)).unwrap();
        write_a_program(
            &volume.folder.path().join("programs/chown"),
            &format!(
                "#!/bin/sh\nfor word; do echo \"$word\" >> '{}'; done\n",
                volume.folder.path().join("given").display()
            ),
        );
        volume
    }

    fn path(&self, below: &str) -> PathBuf {
        self.folder.path().join("volume").join(below)
    }

    fn place(&self) -> PathBuf {
        self.path("usr/local/bin/hivemind")
    }

    fn runs_the_last_step(&self) -> Output {
        let package = self.folder.path().join("package");
        let programs = self.folder.path().join("programs");
        Command::new("sh")
            .arg(package.join("postinstall"))
            .args(["/hivemind-macos.pkg", "/"])
            .arg(self.path(""))
            .arg("/")
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin", programs.display()))
            .output()
            .unwrap()
    }

    fn installs(&self) {
        let ran = self.runs_the_last_step();
        assert_eq!(ran.status.code(), Some(0), "{}", text_of(&ran));
        assert_eq!(
            fs::read_to_string(self.place()).unwrap(),
            program_that_says(VERSION)
        );
        assert_eq!(mode_of(&self.place()), 0o755);
        let notices = self.path(FOLDER_OF_THE_NOTICES).join(NOTICES);
        assert_eq!(fs::read_to_string(&notices).unwrap(), notices_of(VERSION));
        assert_eq!(mode_of(&notices), 0o644);
    }

    fn paths_given_to_root(&self) -> Vec<String> {
        let given = fs::read_to_string(self.folder.path().join("given")).unwrap();
        let (owners, paths): (Vec<_>, Vec<_>) = given.lines().partition(|word| !word.contains('/'));
        assert_eq!(owners.len(), paths.len(), "{given}");
        assert!(owners.iter().all(|owner| *owner == "root:wheel"), "{given}");
        let volume = format!("{}/", self.folder.path().join("volume").display());
        paths
            .iter()
            .map(|path| path.strip_prefix(&volume).unwrap().to_owned())
            .collect()
    }
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn a_mac_without_the_folders() {
    let volume = Volume::new();

    volume.installs();

    let given = volume.paths_given_to_root();
    for folder in [&FOLDERS[..], &[FOLDER_OF_THE_NOTICES]].concat() {
        assert!(given.iter().any(|path| path == folder), "{folder}");
        assert_eq!(mode_of(&volume.path(folder)), 0o755, "{folder}");
    }
    assert_eq!(given.len(), 7, "{given:?}");
    assert_eq!(names_in(&volume.path("usr/local/bin")), ["hivemind"]);
    assert_eq!(names_in(&volume.path(FOLDER_OF_THE_NOTICES)), [NOTICES]);
}

#[test]
fn a_folder_of_a_user() {
    let volume = Volume::new();
    for folder in FOLDERS {
        let folder = volume.path(folder);
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("other"), "of the user").unwrap();
        give(&folder.join("other"), 0o640);
        give(&folder, 0o775);
    }

    volume.installs();

    let mut given = volume.paths_given_to_root();
    given.sort_unstable();
    let [program, folder, notices] = &given[..] else {
        panic!("{given:?}")
    };
    assert!(program.starts_with("usr/local/bin/.hivemind."));
    assert_eq!(folder, FOLDER_OF_THE_NOTICES);
    assert!(notices.starts_with(&format!("{FOLDER_OF_THE_NOTICES}/.{NOTICES}.")));
    for folder in FOLDERS {
        let folder = volume.path(folder);
        assert_eq!(mode_of(&folder), 0o775);
        let other = folder.join("other");
        assert_eq!(mode_of(&other), 0o640);
        assert_eq!(fs::read_to_string(other).unwrap(), "of the user");
    }
}

#[test]
fn a_link_to_a_folder() {
    let volume = Volume::new();
    let tools = volume.path("opt/tools/bin");
    for folder in [&tools, &volume.path("usr/local")] {
        fs::create_dir_all(folder).unwrap();
    }
    fs::write(tools.join("other"), "other").unwrap();
    let link = volume.path("usr/local/bin");
    symlink(&tools, &link).unwrap();

    volume.installs();

    assert_eq!(fs::read_link(link).unwrap(), tools);
    assert_eq!(names_in(&tools), ["hivemind", "other"]);
    assert_eq!(fs::read_to_string(tools.join("other")).unwrap(), "other");
}

#[test]
fn a_file_and_a_link_at_the_place() {
    for is_a_link in [false, true] {
        let volume = Volume::new();
        fs::create_dir_all(volume.path("usr/local/bin")).unwrap();
        let earlier = if is_a_link {
            let build = volume.path("hivemind");
            symlink(&build, volume.place()).unwrap();
            build
        } else {
            volume.place()
        };
        write_a_program(&earlier, &program_that_says("0.1.0"));
        let file = fs::metadata(&earlier).unwrap().ino();

        volume.installs();

        assert!(!volume.place().is_symlink());
        assert_ne!(fs::metadata(volume.place()).unwrap().ino(), file);
        if is_a_link {
            let kept = fs::read_to_string(earlier).unwrap();
            assert_eq!(kept, program_that_says("0.1.0"));
        }
    }
}

#[test]
fn a_folder_of_that_name() {
    for is_a_link in [false, true] {
        let volume = Volume::new();
        fs::create_dir_all(volume.path("usr/local/bin")).unwrap();
        let folder = if is_a_link {
            let folder = volume.path("folder");
            symlink(&folder, volume.place()).unwrap();
            folder
        } else {
            volume.place()
        };
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("kept"), "kept").unwrap();

        let ran = volume.runs_the_last_step();

        assert_eq!(ran.status.code(), Some(1));
        let said = text_of(&ran);
        let place = volume.place();
        assert!(said.contains(place.to_str().unwrap()), "{said}");
        assert_eq!(names_in(&folder), ["kept"]);
        assert_eq!(names_in(&volume.path("usr/local")), ["bin"]);
        assert_eq!(names_in(&volume.path("usr/local/bin")), ["hivemind"]);
    }
}
