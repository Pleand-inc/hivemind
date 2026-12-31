#![cfg(test)]

mod at_no_other_time;
mod newest;
mod one_version;
mod releases_without_an_archive;
mod script_that_does_not_arrive;
mod told;
mod words;

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::computer::Computer;
use crate::installing_the_program::{Installed, Origin, names_in};
use crate::runs::HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT;

const FIRST: &str = "0.5.0";
const SECOND: &str = "0.6.0";
const NEWEST: &str = "0.7.0";

pub struct Updating {
    pub origin: Origin,
    pub computer: Computer,
}

fn hivemind_that_says(version: &str) -> String {
    format!(
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'hivemind {version}'; exit; fi\n{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT}"
    )
}

fn origin_of_the_releases() -> Origin {
    let origin = Origin::new();
    for version in [FIRST, SECOND, NEWEST] {
        origin.releases(version, &hivemind_that_says(version));
    }
    origin.has_as_the_latest(NEWEST);
    fs::create_dir(origin.path("given-in")).unwrap();
    origin
}

impl Updating {
    fn after_the_installation_of(versions: &[&str]) -> Self {
        Self::on_a_computer_after(Computer::new(), versions)
    }

    fn on_a_computer_after(computer: Computer, versions: &[&str]) -> Self {
        let origin = origin_of_the_releases();
        for version in versions {
            origin.installs(version, &computer);
        }
        origin.forgets_what_was_asked();
        Self { origin, computer }
    }

    fn command_of(&self, hivemind: &Path, words: &[&str]) -> Command {
        let mut command = Command::new(hivemind);
        command
            .arg("update")
            .args(words)
            .current_dir(self.origin.path("given-in"));
        self.origin.is_reached_by(&self.computer, command)
    }

    fn updates(&self, words: &[&str]) -> Installed {
        Installed {
            output: self
                .command_of(&self.computer.place(), words)
                .output()
                .unwrap(),
        }
    }

    fn assert_that_no_file_is_left_beside_the_installation(&self) {
        for folder in ["temporary", "given-in"] {
            assert_eq!(names_in(&self.origin.path(folder)), [""; 0], "{folder}");
        }
    }
}
