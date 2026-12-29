#![cfg(test)]

use std::fs;
use std::process::Output;

use tempfile::TempDir;

use crate::agent::write_a_program;
use crate::computer::text_of;
use crate::releases::{LOOK_AT_THE_VERSION, step_of_the_release};

const TAGS: [&str; 2] = ["v0.2.0", "v0.9.1"];
const THE_ONE_QUESTION_TO_GIT: &str = "ls-remote --tags --refs origin\n";

struct Look {
    output: Output,
    asked_of_git: String,
}

fn look_with_a_git_that(answers: &str, version: &str) -> Look {
    let folder = TempDir::new().unwrap();
    let programs = folder.path().join("programs");
    let asked = folder.path().join("asked");
    fs::create_dir(&programs).unwrap();
    write_a_program(
        &programs.join("git"),
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n{answers}\n",
            asked.display()
        ),
    );
    fs::write(
        folder.path().join("Cargo.toml"),
        format!("[workspace.package]\nversion = \"{version}\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    let output = step_of_the_release("look", LOOK_AT_THE_VERSION, folder.path())
        .env("PATH", format!("{}:/usr/bin:/bin", programs.display()))
        .output()
        .unwrap();
    Look {
        output,
        asked_of_git: fs::read_to_string(asked).unwrap(),
    }
}

fn look_at(version: &str, tags: &[&str]) -> Look {
    let print = r"printf '51226c8f\trefs/tags/%s\n'";
    let answers = if tags.is_empty() {
        String::new()
    } else {
        format!("{print} {}", tags.join(" "))
    };
    look_with_a_git_that(&answers, version)
}

#[test]
fn a_version_that_is_new() {
    for tags in [&[][..], &TAGS[..]] {
        let look = look_at("0.10.0", tags);

        assert_eq!(look.output.status.code(), Some(0), "{tags:?}");
    }
}

#[test]
fn a_version_that_is_not_new() {
    for version in ["0.9.1", "0.2.0", "0.3.0", "1.0.0-rc.1"] {
        let look = look_at(version, &TAGS);

        assert_eq!(look.output.status.code(), Some(1), "{version}");
        assert!(text_of(&look.output).contains(version), "{version}");
        assert_eq!(look.asked_of_git, THE_ONE_QUESTION_TO_GIT);
    }
}

#[test]
fn a_tag_of_another_form() {
    let look = look_at("0.10.0", &["v0.9.1", "vendor-1", "v2", "v1.0.0-rc.1"]);

    assert_eq!(look.output.status.code(), Some(0));
}

#[test]
fn tags_that_cannot_be_read() {
    let look = look_with_a_git_that("echo 'fatal: unable to access' >&2; exit 128", "0.10.0");

    assert!(!look.output.status.success());
    assert_eq!(look.asked_of_git, THE_ONE_QUESTION_TO_GIT);
}
