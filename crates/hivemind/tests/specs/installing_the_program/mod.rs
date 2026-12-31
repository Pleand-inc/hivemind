#![cfg(test)]

mod last_step;
mod old_place_of_the_notices;
mod oldest_macos;
mod on_the_computer;
mod one_at_a_time;
mod outliving;
#[cfg(target_os = "macos")]
mod package;
mod place;
mod program_of_the_package;
mod readme;
mod refusals;
mod replacing;
mod script;
mod shell;
mod versions;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::agent::write_a_program;
use crate::computer::{Computer, text_of};
use crate::repository::text_of_the_file;

pub const NOTICES: &str = "THIRD-PARTY-NOTICES.txt";
pub const SUMS: &str = "SHA256SUMS";
pub const AMD64: &str = "hivemind-linux-amd64.tar.gz";
const ARM64: &str = "hivemind-linux-arm64.tar.gz";
const FOR_MACOS: &str = "hivemind-macos.tar.gz";
const PATH_OF_THE_SYSTEM: &str = "/usr/bin:/bin:/usr/sbin:/sbin";
const PLACE_OF_THE_PACKAGE: &str = "/usr/local/bin/hivemind";

const CURL: &str = r#"
file=
fails=no
follows=no
previous=
for word; do
  [ "$previous" = --output ] && file=$word
  case $word in --fail) fails=yes ;; --location) follows=yes ;; -fsSLO) fails=yes follows=yes file=- ;; esac
  previous=$word
done
echo "$word" >> "$here/asked"
[ "$file" != - ] || file=${word##*/}
[ -z "$file" ] || exec > "$file"
[ "$follows" = yes ] || exit 0
served=$here/served/${word#https://github.com/Pleand-inc/hivemind/releases/}
while [ -e "$served.held-back" ]; do sleep 0.05; done
if [ -f "$served.broken-off" ]; then
  cat "$served.broken-off"
  echo 'curl: (18) end of response with bytes missing' >&2
  exit 18
fi
if [ -f "$served" ]; then cat "$served"; exit 0; fi
if [ "$fails" = no ]; then echo 'Not Found'; exit 0; fi
echo 'curl: (22) The requested URL returned error: 404' >&2
exit 22"#;
const UNAME: &str = r#"
case $1 in -s) cat "$here/system" ;; -m) cat "$here/processor" ;; esac"#;
const SW_VERS: &str = r#"
[ "$1" = -productVersion ] || exit 1
if [ "${SYSTEM_VERSION_COMPAT:-1}" = 0 ]; then cat "$here/macos"; else echo 10.16; fi"#;
const SUDO: &str = r#"
echo "$*" >> "$here/asked-of-sudo"
exit 1"#;

pub struct Origin {
    folder: TempDir,
}

pub struct Installed {
    pub output: Output,
}

#[derive(Debug, PartialEq)]
pub enum Kept {
    Folder,
    File(Vec<u8>),
    Link(PathBuf),
}

#[derive(Debug, PartialEq)]
pub struct Entry {
    mode: u32,
    kept: Kept,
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
    let packed = Command::new("tar")
        .arg("-czf")
        .arg(archive)
        .arg("-C")
        .arg(folder.path())
        .args(names_in(folder.path()))
        .output()
        .unwrap();
    assert!(packed.status.success(), "{}", text_of(&packed));
}

pub fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn entry_at(path: &Path) -> Entry {
    let found = fs::symlink_metadata(path).unwrap();
    let kept = if found.is_symlink() {
        Kept::Link(fs::read_link(path).unwrap())
    } else if found.is_dir() {
        Kept::Folder
    } else {
        Kept::File(fs::read(path).unwrap())
    };
    Entry {
        mode: found.permissions().mode(),
        kept,
    }
}

fn entries_below(folder: &Path) -> BTreeMap<PathBuf, Entry> {
    let mut entries = BTreeMap::new();
    for name in names_in(folder) {
        let path = folder.join(name);
        let entry = entry_at(&path);
        if entry.kept == Kept::Folder {
            entries.append(&mut entries_below(&path));
        }
        entries.insert(path, entry);
    }
    entries
}

fn program_in(archive: &Path) -> Vec<u8> {
    let unpacked = Command::new("tar")
        .arg("-xzOf")
        .arg(archive)
        .arg("hivemind")
        .output()
        .unwrap();
    assert!(unpacked.status.success(), "{}", text_of(&unpacked));
    unpacked.stdout
}

fn script_of(version: &str) -> String {
    text_of_the_file("release/install.sh").replace("@VERSION@", version)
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

    pub fn own_folder_of_the_program(&self) -> PathBuf {
        self.local().join("share/hivemind")
    }

    pub fn folder_of_the_versions(&self) -> PathBuf {
        self.own_folder_of_the_program().join("versions")
    }

    pub fn folder_of(&self, version: &str) -> PathBuf {
        self.folder_of_the_versions().join(version)
    }

    pub fn program_of(&self, version: &str) -> PathBuf {
        self.folder_of(version).join("hivemind")
    }

    pub fn versions(&self) -> Vec<String> {
        names_in(&self.folder_of_the_versions())
    }

    pub fn local_as_it_is(&self) -> BTreeMap<PathBuf, Entry> {
        entries_below(&self.local())
    }

    pub fn files_in_local(&self) -> BTreeMap<PathBuf, Entry> {
        let mut entries = self.local_as_it_is();
        entries.retain(|_, entry| entry.kept != Kept::Folder);
        entries
    }

    pub fn has_the_program_of_an_earlier_release(&self, version: &str) {
        for folder in [self.folder_of_the_place(), self.folder_of_the_notices()] {
            fs::create_dir_all(folder).unwrap();
        }
        write_a_program(&self.place(), &program_that_says(version));
        fs::write(self.place_of_the_notices(), notices_of(version)).unwrap();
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
        for (name, script) in [
            ("curl", CURL),
            ("uname", UNAME),
            ("sw_vers", SW_VERS),
            ("sudo", SUDO),
        ] {
            origin.write_the_program(name, script);
        }
        origin.is_asked_by("Linux", "x86_64");
        origin
    }

    pub fn of(version: &str) -> Self {
        Self::of_each([version])
    }

    pub fn of_each<const COUNT: usize>(versions: [&str; COUNT]) -> Self {
        let origin = Self::new();
        for version in versions {
            origin.releases(version, &program_that_says(version));
        }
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

    pub fn is_asked_by_macos(&self, version: &str, processor: &str) {
        self.is_asked_by("Darwin", processor);
        fs::write(self.path("macos"), format!("{version}\n")).unwrap();
    }

    pub fn served(&self, version: &str, file: &str) -> PathBuf {
        self.path(&format!("served/download/v{version}")).join(file)
    }

    pub fn place_of_the_package(&self) -> PathBuf {
        self.path("package/hivemind")
    }

    pub fn releases(&self, version: &str, program: &str) {
        fs::create_dir_all(self.served(version, "")).unwrap();
        for (archive, last_line) in [
            (AMD64, "exit 0"),
            (ARM64, "exit"),
            (FOR_MACOS, "exit \"0\""),
        ] {
            pack_into(&self.served(version, archive), |folder| {
                write_a_program(
                    &folder.join("hivemind"),
                    &format!("{program}\n{last_line}\n"),
                );
                fs::write(folder.join(NOTICES), notices_of(version)).unwrap();
            });
        }
        let script = script_of(version);
        assert_eq!(script.matches(PLACE_OF_THE_PACKAGE).count(), 1);
        let place = self.place_of_the_package();
        fs::write(
            self.served(version, "install.sh"),
            script.replace(PLACE_OF_THE_PACKAGE, place.to_str().unwrap()),
        )
        .unwrap();
        self.writes_the_checksums_of(version);
    }

    pub fn has_as_the_latest(&self, version: &str) {
        fs::create_dir(self.path("served/latest")).unwrap();
        symlink(
            self.served(version, ""),
            self.path("served/latest/download"),
        )
        .unwrap();
    }

    pub fn writes_the_checksums_of(&self, version: &str) {
        let sums = Command::new("shasum")
            .args(["--algorithm", "256", AMD64, ARM64, FOR_MACOS])
            .current_dir(self.served(version, ""))
            .output()
            .unwrap();
        assert!(sums.status.success(), "{}", text_of(&sums));
        fs::write(self.served(version, SUMS), sums.stdout).unwrap();
    }

    pub fn changes_a_byte_of(&self, version: &str, file: &str) {
        let served = self.served(version, file);
        let mut bytes = fs::read(&served).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(served, bytes).unwrap();
    }

    pub fn breaks_off(&self, version: &str, file: &str) {
        let served = self.served(version, file);
        let bytes = fs::read(&served).unwrap();
        let half = &bytes[..bytes.len() / 2];
        fs::write(served.with_file_name(format!("{file}.broken-off")), half).unwrap();
    }

    pub fn gives_no_answer(&self) {
        fs::rename(self.path("served"), self.path("no-longer-served")).unwrap();
        self.forgets_what_was_asked();
    }

    pub fn path_for(&self, computer: &Computer) -> String {
        format!(
            "{}:{}:{PATH_OF_THE_SYSTEM}",
            self.path("programs").display(),
            computer.folder_of_the_place().display()
        )
    }

    pub fn is_reached_by(&self, computer: &Computer, mut command: Command) -> Command {
        command
            .env_clear()
            .env("HOME", computer.home())
            .env("PATH", self.path_for(computer))
            .env("TMPDIR", self.path("temporary"));
        command
    }

    pub fn installation_with(&self, version: &str, computer: &Computer) -> Command {
        let mut command = Command::new("sh");
        command.arg(self.served(version, "install.sh"));
        self.is_reached_by(computer, command)
    }

    pub fn tries_to_install(&self, version: &str, computer: &Computer) -> Installed {
        Installed {
            output: self.installation_with(version, computer).output().unwrap(),
        }
    }

    pub fn installs(&self, version: &str, computer: &Computer) -> Installed {
        self.tries_to_install(version, computer).done()
    }

    pub fn asked(&self) -> String {
        fs::read_to_string(self.path("asked")).unwrap_or_default()
    }

    pub fn files_asked_for(&self) -> Vec<String> {
        self.asked()
            .lines()
            .map(|address| {
                let (_, below) = address.split_once("/releases/").unwrap();
                below.to_owned()
            })
            .collect()
    }

    pub fn forgets_what_was_asked(&self) {
        fs::write(self.path("asked"), "").unwrap();
    }
}

impl Installed {
    pub fn done(self) -> Self {
        assert_eq!(
            self.output.status.code(),
            Some(0),
            "{}",
            text_of(&self.output)
        );
        self
    }

    pub fn said(&self) -> String {
        String::from_utf8(self.output.stdout.clone()).unwrap()
    }

    pub fn errors(&self) -> String {
        String::from_utf8(self.output.stderr.clone()).unwrap()
    }

    pub fn refusal(&self) -> String {
        assert_eq!(
            self.output.status.code(),
            Some(1),
            "{}",
            text_of(&self.output)
        );
        self.errors()
    }
}
