#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use hivemind::process::Process;
use tempfile::{NamedTempFile, TempDir};

use crate::computer::output_with;
use crate::processes::{end_what_is_left_of, those_that_sleep_of, wait_until};
use crate::runs::PATH;

const TELL: &str = r#"tell() { cat > "$here/$1.new" && mv "$here/$1.new" "$here/$1"; }"#;
const PROLOGUE: &str = r#"
leave_a_session() {
  umask 022
  count=$(wc -l < "$here/sessions")
  id=7c5dcf5d
  [ "$count" -gt 0 ] && id="7c5dcf5$((count + 1))"
  sleep 300 < /dev/null > /dev/null 2>&1 &
  echo "$id $!" >> "$here/sessions"
  echo "session $id"
}
(umask 022; printf '%s\n' "$*" >> "$here/starts")"#;
pub const TELL_THE_PROCESS_AND_WAIT: &str = "echo $$ | tell process\nexec sleep 20";
pub const LIST_THE_SESSIONS: &str = r#"
printf '['
separator=
while read -r id process; do
  printf '%s{"id":"%s","pid":%s}' "$separator" "$id" "$process"
  separator=,
done < "$here/sessions"
printf ']'"#;

pub const END_THE_SESSION_OF_THE_LAST_WORD: &str = r#"
for last; do :; done
while read -r id process; do
  [ "$id" = "$last" ] && kill -9 "$process"
done < "$here/sessions""#;

pub const PRINT_THE_LIST_THAT_IS_KEPT: &str = r#"
printf x >> "$here/starts-of-the-list"
cat "$here/listed""#;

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
    pub fn write(&self, program: &Path, script: &str) {
        write_a_program(
            program,
            &format!(
                "#!/bin/sh\nhere='{}'\n{TELL}\n{script}\n",
                self.folder().display()
            ),
        );
    }

    pub fn that_runs(script: &str) -> Self {
        let agent = Self {
            folder: TempDir::new().unwrap(),
        };
        fs::write(agent.file_of_the_sessions(), "").unwrap();
        agent.starts_sessions_with(script);
        agent.lists_with(LIST_THE_SESSIONS);
        agent
    }

    pub fn starts_sessions_with(&self, script: &str) {
        self.write(&self.program(), &format!("{PROLOGUE}\n{script}"));
    }

    pub fn that_starts_a_session() -> Self {
        Self::that_runs("leave_a_session")
    }

    pub fn that_starts_a_session_after(script: &str) -> Self {
        Self::that_runs(&format!("{script}\nleave_a_session"))
    }

    pub fn lists_with(&self, script: &str) {
        self.write(&self.program_of_the_list(), script);
    }

    pub fn ends_sessions_with(&self, script: &str) -> PathBuf {
        let program = self.folder().join("stop");
        self.write(
            &program,
            &format!("echo \"$(printf '%s|' \"$@\")\" >> \"$here/stops\"\n{script}"),
        );
        program
    }

    pub fn words_of_the_stops(&self) -> Vec<String> {
        fs::read_to_string(self.folder().join("stops"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub fn keeps_as_the_list(&self, entries: &[String]) {
        let list = self.folder().join("listed");
        let whole = list.with_extension("new");
        fs::write(&whole, format!("[{}]", entries.join(","))).unwrap();
        fs::rename(whole, list).unwrap();
    }

    pub fn starts_of_the_list(&self) -> usize {
        fs::read(self.folder().join("starts-of-the-list")).map_or(0, |starts| starts.len())
    }

    pub fn lists(&self, id: &str, process: u32) {
        let sessions = fs::read_to_string(self.file_of_the_sessions()).unwrap();
        let longer = self.folder().join("sessions.new");
        fs::write(&longer, format!("{sessions}{id} {process}\n")).unwrap();
        fs::rename(longer, self.file_of_the_sessions()).unwrap();
    }

    pub fn leaves_a_session(&self) -> Process {
        let printed = NamedTempFile::new().unwrap();
        let status = Command::new("/bin/sh")
            .args([
                "-c",
                "sleep 300 < /dev/null > /dev/null 2>&1 & printf '%s' $!",
            ])
            .stdout(printed.reopen().unwrap())
            .status()
            .unwrap();
        assert!(status.success());
        let number = fs::read_to_string(printed.path()).unwrap().parse().unwrap();
        self.lists("7c5dcf5d", number);
        Process::with_the_number(number).unwrap()
    }

    pub fn processes_of_the_sessions(&self) -> Vec<String> {
        fs::read_to_string(self.file_of_the_sessions())
            .unwrap_or_default()
            .lines()
            .map(|line| line.split_once(' ').unwrap().1.to_owned())
            .collect()
    }

    pub fn process_of_the_session(&self) -> String {
        self.processes_of_the_sessions().pop().unwrap()
    }

    fn file_of_the_sessions(&self) -> PathBuf {
        self.folder().join("sessions")
    }

    pub fn program_of_the_list(&self) -> PathBuf {
        self.folder().join("list")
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

    pub fn program_renamed_to(&self, name: &str) -> PathBuf {
        let renamed = self.folder().join(name);
        fs::rename(self.program(), &renamed).unwrap();
        renamed
    }

    pub fn path_that_finds_it(&self) -> String {
        format!("{}:{PATH}", self.folder().display())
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

impl Drop for TestAgent {
    fn drop(&mut self) {
        end_what_is_left_of(&those_that_sleep_of(&self.processes_of_the_sessions()));
    }
}
