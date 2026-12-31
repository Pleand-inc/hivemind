use std::env;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

#[cfg(target_os = "linux")]
use crate::closed_place_on_linux::{closing, put_into_the_home};
#[cfg(target_os = "macos")]
use crate::closed_place_on_macos::{closing, put_into_the_home};

const FOLDER_OF_THE_PERSON_ALONE: u32 = 0o700;
const PATH_WITHOUT_ONE: &str = "/usr/bin:/bin";
const NAME_OF_THE_HOME: &str = "home";
const TRIES_TO_REMOVE: u32 = 20;
const PAUSE_BETWEEN_TRIES: Duration = Duration::from_millis(100);

pub struct OpenedPath {
    pub outside: PathBuf,
    pub inside: PathBuf,
}

pub struct ClosedPlace {
    pub folder: PathBuf,
    pub home_of_the_person: PathBuf,
    pub reads: Vec<PathBuf>,
    pub opened_in_the_home: Vec<OpenedPath>,
}

fn make(folder: &Path) -> io::Result<()> {
    DirBuilder::new()
        .mode(FOLDER_OF_THE_PERSON_ALONE)
        .recursive(true)
        .create(folder)
}

#[must_use]
pub fn home_in(folder: &Path) -> PathBuf {
    folder.join(NAME_OF_THE_HOME)
}

fn outermost_of(reads: &[PathBuf]) -> Vec<&PathBuf> {
    let mut sorted: Vec<_> = reads.iter().collect();
    sorted.sort();
    sorted.dedup_by(|later, earlier| later.starts_with(earlier));
    sorted
}

impl ClosedPlace {
    pub fn made_in(folder: &Path, person: &Path, reads: &[PathBuf]) -> io::Result<Self> {
        make(folder)?;
        let folder = fs::canonicalize(folder)?;
        let home = home_in(&folder);
        let place = Self {
            home_of_the_person: fs::canonicalize(person)?,
            reads: reads
                .iter()
                .map(fs::canonicalize)
                .collect::<Result<_, _>>()?,
            opened_in_the_home: outermost_of(reads)
                .into_iter()
                .filter_map(|read| Some((read, read.strip_prefix(person).ok()?)))
                .map(|(read, within)| {
                    fs::canonicalize(read).map(|outside| OpenedPath {
                        outside,
                        inside: home.join(within),
                    })
                })
                .collect::<Result<_, _>>()?,
            folder,
        };
        for needed in [place.code(), home, place.temporary(), place.run()] {
            make(&needed)?;
        }
        for opened in &place.opened_in_the_home {
            opened.inside.parent().map_or(Ok(()), make)?;
            put_into_the_home(opened)?;
        }
        Ok(place)
    }

    #[must_use]
    pub fn code(&self) -> PathBuf {
        self.folder.join("code")
    }

    #[must_use]
    pub fn temporary(&self) -> PathBuf {
        self.folder.join("tmp")
    }

    fn run(&self) -> PathBuf {
        self.folder.join("run")
    }

    #[must_use]
    pub fn command(&self, words: &[String]) -> Command {
        let mut command = closing(self);
        command
            .args(words)
            .current_dir(self.code())
            .env_clear()
            .env(
                "PATH",
                env::var_os("PATH").unwrap_or_else(|| OsString::from(PATH_WITHOUT_ONE)),
            )
            .env("HOME", home_in(&self.folder))
            .env("TMPDIR", self.temporary())
            .env("XDG_RUNTIME_DIR", self.run())
            .env("LANG", "C.UTF-8");
        command
    }
}

fn give_the_right_to_write_in(folder: &Path) -> io::Result<()> {
    fs::set_permissions(folder, Permissions::from_mode(FOLDER_OF_THE_PERSON_ALONE))?;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            give_the_right_to_write_in(&entry.path())?;
        }
    }
    Ok(())
}

pub fn remove(folder: &Path) -> io::Result<()> {
    for _ in 1..TRIES_TO_REMOVE {
        match fs::remove_dir_all(folder) {
            Ok(()) => return Ok(()),
            Err(cause) if cause.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(cause) if cause.kind() == io::ErrorKind::PermissionDenied => {
                give_the_right_to_write_in(folder)?;
            }
            Err(_) => thread::sleep(PAUSE_BETWEEN_TRIES),
        }
    }
    fs::remove_dir_all(folder)
}
