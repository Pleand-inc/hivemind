use std::ffi::OsString;
use std::fmt;
use std::fs::{self, DirBuilder, File, OpenOptions, Permissions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::iter;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

const PAUSE_BETWEEN_TRIES: Duration = Duration::from_millis(20);
const FOLDER_OF_THE_PERSON_ALONE: u32 = 0o700;
const FILE_OF_THE_PERSON_ALONE: u32 = 0o600;
const END_OF_AN_UNFINISHED_NAME: &str = ".new";

#[derive(Debug)]
pub enum Failure {
    NoHome,
    NotMade(PathBuf, io::Error),
    NotWritten(PathBuf, io::Error),
    NotLocked(PathBuf, io::Error),
    NotRemoved(PathBuf, io::Error),
    NotRead(PathBuf, io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoHome => {
                formatter.write_str("HOME names no folder, and hivemind keeps its files in it.")
            }
            Self::NotMade(folder, cause) => write!(
                formatter,
                "The folder {} could not be made for you alone: {cause}",
                folder.display()
            ),
            Self::NotWritten(file, cause) => {
                write!(
                    formatter,
                    "{} could not be written: {cause}",
                    file.display()
                )
            }
            Self::NotLocked(file, cause) => {
                write!(formatter, "{} could not be locked: {cause}", file.display())
            }
            Self::NotRemoved(file, cause) => {
                write!(
                    formatter,
                    "{} could not be removed: {cause}",
                    file.display()
                )
            }
            Self::NotRead(folder, cause) => {
                write!(formatter, "{} could not be read: {cause}", folder.display())
            }
        }
    }
}

pub enum LockThatWasMade {
    Taken(File),
    IsHeld,
    IsGone,
}

#[derive(Clone)]
pub struct OwnFolder {
    around: Vec<PathBuf>,
    path: PathBuf,
}

fn bring_to_the_disk(folder: &Path) -> io::Result<()> {
    File::open(folder)?.sync_all()
}

fn make_for_the_person_alone(folder: &Path) -> io::Result<()> {
    match DirBuilder::new()
        .mode(FOLDER_OF_THE_PERSON_ALONE)
        .create(folder)
    {
        Ok(()) => folder.parent().map_or(Ok(()), bring_to_the_disk)?,
        Err(cause) if cause.kind() == ErrorKind::AlreadyExists && folder.is_dir() => {}
        Err(cause) => return Err(cause),
    }
    fs::set_permissions(folder, Permissions::from_mode(FOLDER_OF_THE_PERSON_ALONE))
}

#[must_use]
pub fn unfinished(name: &str) -> String {
    format!("{name}{END_OF_AN_UNFINISHED_NAME}")
}

#[must_use]
pub fn finished(name: &str) -> &str {
    name.strip_suffix(END_OF_AN_UNFINISHED_NAME).unwrap_or(name)
}

fn remove_unless_it_is_gone(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(cause) if cause.kind() != ErrorKind::NotFound => Err(cause),
        Ok(()) | Err(_) => Ok(()),
    }
}

fn remove_unless_it_holds_something(folder: &Path) -> io::Result<()> {
    match fs::remove_dir(folder) {
        Ok(()) => Ok(()),
        Err(cause)
            if [ErrorKind::NotFound, ErrorKind::DirectoryNotEmpty].contains(&cause.kind()) =>
        {
            Ok(())
        }
        Err(cause) => Err(cause),
    }
}

fn names_in(folder: &Path) -> io::Result<Vec<OsString>> {
    match fs::read_dir(folder) {
        Ok(entries) => entries
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect(),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(cause) => Err(cause),
    }
}

fn write_whole(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let left_by_a_stopped_run = file;
    remove_unless_it_is_gone(left_by_a_stopped_run)?;
    let mut opened = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(FILE_OF_THE_PERSON_ALONE)
        .open(file)?;
    opened.set_permissions(Permissions::from_mode(FILE_OF_THE_PERSON_ALONE))?;
    opened.write_all(bytes)?;
    opened.sync_all()
}

fn opened_for_a_lock(file: &Path) -> io::Result<File> {
    let opened = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(FILE_OF_THE_PERSON_ALONE)
        .open(file)?;
    opened.set_permissions(Permissions::from_mode(FILE_OF_THE_PERSON_ALONE))?;
    Ok(opened)
}

fn is_locked(file: &Path) -> io::Result<bool> {
    let opened = match File::open(file) {
        Ok(opened) => opened,
        Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(false),
        Err(cause) => return Err(cause),
    };
    match opened.try_lock_shared() {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(cause)) => Err(cause),
    }
}

fn locked_within(longest_wait: Duration, opened: File) -> io::Result<Option<File>> {
    let start = Instant::now();
    loop {
        let is_late = start.elapsed() >= longest_wait;
        match opened.try_lock() {
            Ok(()) => return Ok(Some(opened)),
            Err(TryLockError::WouldBlock) if is_late => return Ok(None),
            Err(TryLockError::WouldBlock) => thread::sleep(PAUSE_BETWEEN_TRIES),
            Err(TryLockError::Error(cause)) => return Err(cause),
        }
    }
}

fn locked_where_it_was_made(longest_wait: Duration, file: &Path) -> io::Result<LockThatWasMade> {
    let opened = match OpenOptions::new().write(true).open(file) {
        Ok(opened) => opened,
        Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(LockThatWasMade::IsGone),
        Err(cause) => return Err(cause),
    };
    let taken = locked_within(longest_wait, opened)?;
    Ok(taken.map_or(LockThatWasMade::IsHeld, LockThatWasMade::Taken))
}

impl OwnFolder {
    #[must_use]
    pub fn of(home: &Path) -> Self {
        Self {
            around: Vec::new(),
            path: home.join(".hivemind"),
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn folder(&self, name: &str) -> Self {
        Self {
            around: self.around.iter().chain([&self.path]).cloned().collect(),
            path: self.path.join(name),
        }
    }

    #[must_use]
    pub fn file(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }

    fn make(&self) -> Result<(), Failure> {
        self.around
            .iter()
            .chain(iter::once(&self.path))
            .try_for_each(|folder| {
                make_for_the_person_alone(folder)
                    .map_err(|cause| Failure::NotMade(folder.clone(), cause))
            })
    }

    fn put_in_place(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let folder = File::open(&self.path)?;
        folder.lock()?;
        let unfinished = self.file(&unfinished(name));
        write_whole(&unfinished, bytes)?;
        fs::rename(&unfinished, self.file(name))?;
        folder.sync_all()
    }

    pub fn write(&self, name: &str, bytes: &[u8]) -> Result<(), Failure> {
        self.make()?;
        self.put_in_place(name, bytes)
            .map_err(|cause| Failure::NotWritten(self.file(name), cause))
    }

    pub fn lock_within(&self, longest_wait: Duration, name: &str) -> Result<Option<File>, Failure> {
        self.make()?;
        let file = self.file(name);
        opened_for_a_lock(&file)
            .and_then(|opened| locked_within(longest_wait, opened))
            .map_err(|cause| Failure::NotLocked(file, cause))
    }

    pub fn lock_that_was_made(
        &self,
        longest_wait: Duration,
        name: &str,
    ) -> Result<LockThatWasMade, Failure> {
        let file = self.file(name);
        locked_where_it_was_made(longest_wait, &file)
            .map_err(|cause| Failure::NotLocked(file, cause))
    }

    pub fn lock_unless_held(&self, name: &str) -> Result<Option<File>, Failure> {
        self.lock_within(Duration::ZERO, name)
    }

    pub fn make_the_file_of_a_lock(&self, name: &str) -> Result<(), Failure> {
        self.make()?;
        let file = self.file(name);
        opened_for_a_lock(&file)
            .map(drop)
            .map_err(|cause| Failure::NotLocked(file, cause))
    }

    pub fn remove(&self, name: &str) -> Result<(), Failure> {
        let file = self.file(name);
        remove_unless_it_is_gone(&file).map_err(|cause| Failure::NotRemoved(file, cause))
    }

    pub fn remove_itself_when_it_is_empty(&self) -> Result<(), Failure> {
        remove_unless_it_holds_something(&self.path)
            .map_err(|cause| Failure::NotRemoved(self.path.clone(), cause))
    }

    pub fn names(&self) -> Result<Vec<OsString>, Failure> {
        names_in(&self.path).map_err(|cause| Failure::NotRead(self.path.clone(), cause))
    }

    pub fn holds_a_lock(&self, name: &str) -> Result<bool, Failure> {
        let file = self.file(name);
        is_locked(&file).map_err(|cause| Failure::NotLocked(file, cause))
    }
}
