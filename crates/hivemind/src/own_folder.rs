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

#[derive(Debug)]
pub enum Failure {
    NotMade(PathBuf, io::Error),
    NotWritten(PathBuf, io::Error),
    NotLocked(PathBuf, io::Error),
    NotRemoved(PathBuf, io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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
        }
    }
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

fn remove_what_a_stopped_run_left(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(cause) if cause.kind() != ErrorKind::NotFound => Err(cause),
        Ok(()) | Err(_) => Ok(()),
    }
}

fn write_whole(file: &Path, bytes: &[u8]) -> io::Result<()> {
    remove_what_a_stopped_run_left(file)?;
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

fn locked_within(longest_wait: Duration, file: &Path) -> io::Result<Option<File>> {
    let start = Instant::now();
    let opened = opened_for_a_lock(file)?;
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
        let unfinished = self.file(&format!("{name}.new"));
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
        locked_within(longest_wait, &file).map_err(|cause| Failure::NotLocked(file, cause))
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
        fs::remove_file(&file).map_err(|cause| Failure::NotRemoved(file, cause))
    }

    pub fn holds_a_lock(&self, name: &str) -> Result<bool, Failure> {
        let file = self.file(name);
        is_locked(&file).map_err(|cause| Failure::NotLocked(file, cause))
    }
}
