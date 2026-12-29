#![cfg(test)]

mod files;
mod notices;
mod version;
mod workflows;

use std::path::Path;
use std::process::{Command, Output};

use crate::repository::{bash, workflow};

const PUBLISHING: &str = "publish";
const LOOK_AT_THE_VERSION: &str = "Fail when the version is not new";
const WRITING_THE_INSTALL_SCRIPT: &str = "Write the install script of this version";

fn step_of_the_release(job: &str, step: &str, folder: &Path) -> Command {
    let release = workflow("release.yml");
    let step = release.jobs[job].step(step);
    let mut command = bash(step.commands());
    command.current_dir(
        step.working_directory
            .as_ref()
            .map_or_else(|| folder.to_owned(), |below| folder.join(below)),
    );
    command
}

pub fn writes_the_install_script_of(version: &str, folder: &Path) -> Output {
    step_of_the_release(PUBLISHING, WRITING_THE_INSTALL_SCRIPT, folder)
        .env("VERSION", version)
        .output()
        .unwrap()
}
