#![cfg(test)]

mod last_step;
mod oldest_macos;
#[cfg(target_os = "macos")]
mod package;
mod place;
mod readme;
mod refusals;
mod replacing;
mod script;
mod shell;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::agent::write_a_program;
use crate::computer::{Computer, text_of};
use crate::releases::writes_the_install_script_of;
use crate::repository::root;

const NOTICES: &str = "THIRD-PARTY-NOTICES.txt";
const SUMS: &str = "SHA256SUMS";
const AMD64: &str = "hivemind-linux-amd64.tar.gz";
const ARM64: &str = "hivemind-linux-arm64.tar.gz";
const PATH_OF_THE_SYSTEM: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

const CURL: &str = r#"
file=
fails=no
follows=no
previous=
for word; do
  [ "$previous" = --output ] && file=$word
  case $word in --fail) fails=yes ;; --location) follows=yes ;; -fsSLO) fails=yes follows=yes ;; esac
  previous=$word
done
echo "$word" >> "$here/asked"
served=$here/served/${word#https://github.com/Pleand-inc/hivemind/releases/}
[ -n "$file" ] || file=${word##*/}
if [ "$follows" = no ]; then : > "$file"; exit 0; fi
if [ -f "$served.broken-off" ]; then
  cat "$served.broken-off" > "$file"
  echo 'curl: (18) end of response with bytes missing' >&2
  exit 18
fi
if [ -f "$served" ]; then cat "$served" > "$file"; exit 0; fi
if [ "$fails" = no ]; then echo 'Not Found' > "$file"; exit 0; fi
echo 'curl: (22) The requested URL returned error: 404' >&2
exit 22"#;
const UNAME: &str = r#"
case $1 in -s) cat "$here/system" ;; -m) cat "$here/processor" ;; esac"#;
const SUDO: &str = r#"
echo "$*" >> "$here/asked-of-sudo"
exit 1"#;

pub struct Origin {
    folder: TempDir,
}

pub struct Installed {
    pub output: Output,
}

pub fn program_that_says(version: &str) -> String {
    format!("#!/bin/sh\necho 'hivemind {version}'\n")
}

pub fn notices_of(version: &str) -> String {
    format!("the notices of {version}")
}

pub fn pack_into(archive: &Path, fill: impl Fn(&Path)) {
    let folder = TempDir::new().unwrap();
    fill(folder.path());
    let names = fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name());
    let packed = Command::new("tar")
        .arg("-czf")
        .arg(archive)
        .arg("-C")
        .arg(folder.path())
        .args(names)
        .output()
        .unwrap();
    assert!(packed.status.success(), "{}", text_of(&packed));
}

fn files_under(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    if folder.is_dir() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files.append(&mut files_under(&path));
            } else {
                let bytes = fs::read(&path).unwrap();
                files.insert(path, bytes);
            }
        }
    }
    files
}

impl Computer {
    pub fn local(&self) -> PathBuf {
        self.home().join(".local")
    }

    pub fn folder_of_the_place(&self) -> PathBuf {
        self.local().join("bin")
    }

    pub fn place(&self) -> PathBuf {
        self.folder_of_the_place().join("hivemind")
    }

    pub fn folder_of_the_notices(&self) -> PathBuf {
        self.local().join("share/doc/hivemind")
    }

    pub fn place_of_the_notices(&self) -> PathBuf {
        self.folder_of_the_notices().join(NOTICES)
    }

    pub fn files_in_local(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        files_under(&self.local())
    }

    pub fn version_at_the_place(&self) -> String {
        let ran = self
            .at_home(self.place().to_str().unwrap())
            .arg("--version")
            .output();
        text_of(&ran.unwrap())
    }
}

impl Origin {
    pub fn new() -> Self {
        let origin = Self {
            folder: TempDir::new().unwrap(),
        };
        for below in ["programs", "served", "temporary"] {
            fs::create_dir(origin.path(below)).unwrap();
        }
        for (name, script) in [("curl", CURL), ("uname", UNAME), ("sudo", SUDO)] {
            origin.write_the_program(name, script);
        }
        origin.is_asked_by("Linux", "x86_64");
        origin
    }

    pub fn of(version: &str) -> Self {
        let origin = Self::new();
        origin.releases(version, &program_that_says(version));
        origin
    }

    pub fn path(&self, below: &str) -> PathBuf {
        self.folder.path().join(below)
    }

    pub fn write_the_program(&self, name: &str, script: &str) {
        write_a_program(
            &self.path("programs").join(name),
            &format!(
                "#!/bin/sh\nhere='{}'\n{script}\n",
                self.folder.path().display()
            ),
        );
    }

    pub fn is_asked_by(&self, system: &str, processor: &str) {
        fs::write(self.path("system"), format!("{system}\n")).unwrap();
        fs::write(self.path("processor"), format!("{processor}\n")).unwrap();
    }

    pub fn served(&self, version: &str, file: &str) -> PathBuf {
        self.path(&format!("served/download/v{version}")).join(file)
    }

    pub fn releases(&self, version: &str, program: &str) {
        fs::create_dir_all(self.served(version, "")).unwrap();
        for (archive, last_line) in [(AMD64, "exit 0"), (ARM64, "exit")] {
            pack_into(&self.served(version, archive), |folder| {
                write_a_program(
                    &folder.join("hivemind"),
                    &format!("{program}\n{last_line}\n"),
                );
                fs::write(folder.join(NOTICES), notices_of(version)).unwrap();
            });
        }
        let scripts = TempDir::new().unwrap();
        for below in ["release", "files"] {
            fs::create_dir(scripts.path().join(below)).unwrap();
        }
        fs::copy(
            root().join("release/install.sh"),
            scripts.path().join("release/install.sh"),
        )
        .unwrap();
        let written = writes_the_install_script_of(version, scripts.path());
        assert!(written.status.success(), "{}", text_of(&written));
        fs::copy(
            scripts.path().join("files/install.sh"),
            self.served(version, "install.sh"),
        )
        .unwrap();
        self.writes_the_checksums_of(version);
    }

    pub fn writes_the_checksums_of(&self, version: &str) {
        let sums = Command::new("shasum")
            .args(["--algorithm", "256", AMD64, ARM64])
            .current_dir(self.served(version, ""))
            .output()
            .unwrap();
        assert!(sums.status.success(), "{}", text_of(&sums));
        fs::write(self.served(version, SUMS), sums.stdout).unwrap();
    }

    pub fn path_for(&self, computer: &Computer) -> String {
        format!(
            "{}:{}:{PATH_OF_THE_SYSTEM}",
            self.path("programs").display(),
            computer.folder_of_the_place().display()
        )
    }

    pub fn installation_with(&self, version: &str, computer: &Computer) -> Command {
        let mut command = Command::new("sh");
        command
            .arg(self.served(version, "install.sh"))
            .env_clear()
            .env("HOME", computer.home())
            .env("PATH", self.path_for(computer))
            .env("TMPDIR", self.path("temporary"));
        command
    }

    pub fn tries_to_install(&self, version: &str, computer: &Computer) -> Installed {
        Installed {
            output: self.installation_with(version, computer).output().unwrap(),
        }
    }

    pub fn installs(&self, version: &str, computer: &Computer) -> Installed {
        let installed = self.tries_to_install(version, computer);
        assert_eq!(
            installed.output.status.code(),
            Some(0),
            "{}",
            text_of(&installed.output)
        );
        installed
    }

    pub fn asked(&self) -> String {
        fs::read_to_string(self.path("asked")).unwrap_or_default()
    }
}

impl Installed {
    pub fn said(&self) -> String {
        String::from_utf8(self.output.stdout.clone()).unwrap()
    }

    pub fn refusal(&self) -> String {
        assert_eq!(
            self.output.status.code(),
            Some(1),
            "{}",
            text_of(&self.output)
        );
        String::from_utf8(self.output.stderr.clone()).unwrap()
    }
}
