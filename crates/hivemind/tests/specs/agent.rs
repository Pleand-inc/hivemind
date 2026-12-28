#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

use crate::computer::output_with;
use crate::processes::wait_until;

const PROLOGUE: &str = r#"
tell() { cat > "$here/$1.new" && mv "$here/$1.new" "$here/$1"; }
printf '%s\n' "$*" >> "$here/starts""#;
pub const TELL_THE_PROCESS_AND_WAIT: &str = "echo $$ | tell process\nexec sleep 20";

pub struct TestAgent {
    folder: TempDir,
}

pub fn write_a_program(path: &Path, script: &str) {
    let written = output_with(
        Command::new("sh")
            .args(["-c", r#"cat > "$0" && chmod 755 "$0""#])
            .arg(path),
        script.as_bytes(),
    );
    assert!(written.status.success());
}

pub fn copy_a_program(from: &Path, to: &Path) {
    let status = Command::new("cp").arg(from).arg(to).status().unwrap();
    assert!(status.success());
}

impl TestAgent {
    pub fn that_runs(script: &str) -> Self {
        let agent = Self {
            folder: TempDir::new().unwrap(),
        };
        write_a_program(
            &agent.program(),
            &format!(
                "#!/bin/sh\nhere='{}'\n{PROLOGUE}\n{script}\n",
                agent.folder().display()
            ),
        );
        agent
    }

    pub fn that_starts_a_session() -> Self {
        Self::that_runs("exit 0")
    }

    pub fn works_started(&self) -> Vec<String> {
        fs::read_to_string(self.folder().join("starts"))
            .unwrap_or_default()
            .lines()
            .map(|text| {
                let (_, rest) = text.split_once("It is for the work ").unwrap();
                rest.split_once(',').unwrap().0.to_owned()
            })
            .collect()
    }

    pub fn folder(&self) -> &Path {
        self.folder.path()
    }

    pub fn program(&self) -> PathBuf {
        self.folder().join("agent")
    }

    pub fn has_told(&self, name: &str) -> bool {
        self.folder().join(name).exists()
    }

    pub fn told(&self, name: &str) -> String {
        wait_until(name, || self.has_told(name));
        fs::read_to_string(self.folder().join(name)).unwrap()
    }

    pub fn process(&self, name: &str) -> String {
        self.told(name).trim().to_owned()
    }
}
