use std::fmt;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

use crate::hook_in_the_settings::{self, Programs, programs_of_the_hook_in, put_in, take_out};
use crate::json::{Json, Object};

const FILE: &str = "settings.json";
const FOLDER_OF_THE_PERSON_ALONE: u32 = 0o700;

#[derive(Debug)]
pub enum Failure {
    NotRead(PathBuf, io::Error),
    NoJson(PathBuf, serde_json::Error),
    NoObject(PathBuf),
    Hook(PathBuf, hook_in_the_settings::Failure),
    NotPutIntoJson(PathBuf, serde_json::Error),
    NotWritten(PathBuf, io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(file, cause) => {
                write!(formatter, "{} could not be read: {cause}", file.display())
            }
            Self::NoJson(file, place) => write!(
                formatter,
                "{} is no JSON: it breaks off or goes wrong at line {}, column {}.",
                file.display(),
                place.line(),
                place.column()
            ),
            Self::NoObject(file) => {
                write!(formatter, "{} is no object in JSON.", file.display())
            }
            Self::Hook(file, cause) => write!(
                formatter,
                "{} cannot hold the hook of hivemind: {cause}.",
                file.display()
            ),
            Self::NotPutIntoJson(file, cause) => write!(
                formatter,
                "What {} is to hold could not be put into JSON: {cause}",
                file.display()
            ),
            Self::NotWritten(file, cause) => write!(
                formatter,
                "{} could not be written: {cause}",
                file.display()
            ),
        }
    }
}

pub struct SettingsFile {
    path: PathBuf,
}

fn whole_text_of(settings: &Object) -> Result<Vec<u8>, serde_json::Error> {
    let mut text = serde_json::to_vec_pretty(settings)?;
    text.push(b'\n');
    Ok(text)
}

fn bytes_in(file: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(file) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(None),
        Err(cause) => Err(cause),
    }
}

fn folder_around(file: &Path) -> &Path {
    file.parent().unwrap_or(file)
}

fn file_at_the_end_of_the_links(file: &Path) -> PathBuf {
    let mut file = file.to_owned();
    while let Ok(named) = fs::read_link(&file) {
        file = folder_around(&file).join(named);
    }
    file
}

fn written_beside(file: &Path, text: &[u8]) -> io::Result<NamedTempFile> {
    let folder = folder_around(file);
    DirBuilder::new()
        .recursive(true)
        .mode(FOLDER_OF_THE_PERSON_ALONE)
        .create(folder)?;
    let mut beside = NamedTempFile::new_in(folder)?;
    match OpenOptions::new().write(true).open(file) {
        Ok(earlier) => beside
            .as_file()
            .set_permissions(earlier.metadata()?.permissions())?,
        Err(cause) if cause.kind() == ErrorKind::NotFound => {}
        Err(cause) => return Err(cause),
    }
    beside.write_all(text)?;
    beside.as_file().sync_all()?;
    Ok(beside)
}

impl SettingsFile {
    #[must_use]
    pub fn in_the_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(FILE),
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn bytes(&self) -> Result<Option<Vec<u8>>, Failure> {
        bytes_in(&self.path).map_err(|cause| Failure::NotRead(self.path.clone(), cause))
    }

    fn settings_in(&self, bytes: Option<&[u8]>) -> Result<Object, Failure> {
        let Some(bytes) = bytes else {
            return Ok(Object::new());
        };
        match Json::in_the_text(bytes) {
            Ok(Json::Object(settings)) => Ok(settings),
            Ok(Json::List(_) | Json::AsItWasWritten(_)) => {
                Err(Failure::NoObject(self.path.clone()))
            }
            Err(place) => Err(Failure::NoJson(self.path.clone(), place)),
        }
    }

    fn text_of(&self, settings: &Object) -> Result<Vec<u8>, Failure> {
        whole_text_of(settings).map_err(|cause| Failure::NotPutIntoJson(self.path.clone(), cause))
    }

    fn write_unless_it_changed(&self, text: &[u8], since: Option<&[u8]>) -> Result<bool, Failure> {
        let not_written = |cause| Failure::NotWritten(self.path.clone(), cause);
        let file = file_at_the_end_of_the_links(&self.path);
        let beside = written_beside(&file, text).map_err(not_written)?;
        let is_as_it_was = self.bytes()?.as_deref() == since;
        if is_as_it_was {
            beside
                .persist(file)
                .map_err(|failure| not_written(failure.error))?;
        }
        Ok(is_as_it_was)
    }

    pub fn change(
        &self,
        change: impl Fn(&mut Object) -> Result<(), hook_in_the_settings::Failure>,
    ) -> Result<(), Failure> {
        loop {
            let found = self.bytes()?;
            let mut settings = self.settings_in(found.as_deref())?;
            let before = self.text_of(&settings)?;
            change(&mut settings).map_err(|cause| Failure::Hook(self.path.clone(), cause))?;
            let text = self.text_of(&settings)?;
            if text == before || self.write_unless_it_changed(&text, found.as_deref())? {
                return Ok(());
            }
        }
    }

    pub fn put_the_hook_in(&self, hivemind: &Path) -> Result<(), Failure> {
        self.change(|settings| put_in(settings, hivemind))
    }

    pub fn take_the_hook_out(&self, hivemind: &Path) -> Result<(), Failure> {
        self.change(|settings| take_out(settings, hivemind))
    }

    pub fn programs_of_the_hook(&self, hivemind: &Path) -> Result<Programs, Failure> {
        let settings = self.settings_in(self.bytes()?.as_deref())?;
        programs_of_the_hook_in(&settings, hivemind)
            .map_err(|cause| Failure::Hook(self.path.clone(), cause))
    }
}
