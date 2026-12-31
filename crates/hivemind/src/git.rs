use std::env;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::Command;

const BEGINNING_OF_A_VARIABLE_OF_GIT: &[u8] = b"GIT_";
const LENGTH_OF_A_COMMIT_IN_SHA_1: usize = 40;

#[must_use]
pub fn git_in(folder: &Path) -> Command {
    let mut git = Command::new("git");
    for (name, _) in env::vars_os() {
        if name.as_bytes().starts_with(BEGINNING_OF_A_VARIABLE_OF_GIT) {
            git.env_remove(name);
        }
    }
    git.arg("-C").arg(folder).env("GIT_TERMINAL_PROMPT", "0");
    git
}

#[must_use]
pub fn git_without_settings_in(folder: &Path) -> Command {
    let mut git = git_in(folder);
    git.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null");
    git
}

#[must_use]
pub fn branch_of_the_part(number: usize) -> String {
    format!("refs/heads/part-{number}")
}

#[must_use]
pub fn word_for_commits_of(mut lengths: impl Iterator<Item = usize>) -> &'static str {
    if lengths.all(|length| length == LENGTH_OF_A_COMMIT_IN_SHA_1) {
        "--object-format=sha1"
    } else {
        "--object-format=sha256"
    }
}
