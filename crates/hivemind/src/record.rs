use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::identifier::Identifier;
use crate::own_folder::{self, OwnFolder};
use crate::requests::{Reason, Step};

const FOLDER: &str = "works";
const END_OF_A_NAME: &str = ".json";

#[derive(Debug)]
pub enum Failure {
    NotRead(PathBuf, io::Error),
    AnotherForm(PathBuf, serde_json::Error),
    OfAnotherWork(PathBuf),
    NotPutIntoJson(serde_json::Error),
    NotKept(own_folder::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(file, cause) => {
                write!(formatter, "{} could not be read: {cause}", file.display())
            }
            Self::AnotherForm(file, place) => write!(
                formatter,
                "{} is no record of a work that hivemind can read: see line {}, column {}.",
                file.display(),
                place.line(),
                place.column()
            ),
            Self::OfAnotherWork(file) => write!(
                formatter,
                "{} holds the record of another work than its name says.",
                file.display()
            ),
            Self::NotPutIntoJson(cause) => {
                write!(
                    formatter,
                    "The record of the work could not be put into JSON: {cause}"
                )
            }
            Self::NotKept(cause) => {
                write!(formatter, "The record of the work was not kept. {cause}")
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    Starting,
    Started,
    Failed(Reason),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub id: Identifier,
    pub asks: String,
    pub state: State,
    pub told: bool,
}

#[derive(Deserialize, Serialize)]
struct Written {
    id: String,
    asks: String,
    state: State,
    told: bool,
}

fn file_name(id: &Identifier) -> String {
    format!("{}{END_OF_A_NAME}", id.text())
}

fn identifier_in(file_name: &str) -> Option<Identifier> {
    Identifier::of(file_name.strip_suffix(END_OF_A_NAME)?)
}

impl Record {
    #[must_use]
    pub const fn step(&self) -> Step {
        match self.state {
            State::Starting => Step::StartFailed(Reason::OutcomeUnknown),
            State::Started => Step::SessionStarted,
            State::Failed(reason) => Step::StartFailed(reason),
        }
    }

    pub fn write(&self, own: &OwnFolder) -> Result<(), Failure> {
        let written = Written {
            id: self.id.text().to_owned(),
            asks: self.asks.clone(),
            state: self.state,
            told: self.told,
        };
        let bytes = serde_json::to_vec(&written).map_err(Failure::NotPutIntoJson)?;
        own.folder(FOLDER)
            .write(&file_name(&self.id), &bytes)
            .map_err(Failure::NotKept)
    }
}

pub fn of_the_work(own: &OwnFolder, id: Identifier) -> Result<Option<Record>, Failure> {
    let file = own.folder(FOLDER).file(&file_name(&id));
    let bytes = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(None),
        Err(cause) => return Err(Failure::NotRead(file, cause)),
    };
    let written: Written = match serde_json::from_slice(&bytes) {
        Ok(written) => written,
        Err(place) => return Err(Failure::AnotherForm(file, place)),
    };
    if written.id != id.text() {
        return Err(Failure::OfAnotherWork(file));
    }
    Ok(Some(Record {
        id,
        asks: written.asks,
        state: written.state,
        told: written.told,
    }))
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

pub fn all(own: &OwnFolder) -> Result<Vec<Record>, Failure> {
    let works = own.folder(FOLDER);
    names_in(works.path())
        .map_err(|cause| Failure::NotRead(works.path().to_owned(), cause))?
        .iter()
        .filter_map(|name| identifier_in(name.to_str()?))
        .filter_map(|id| of_the_work(own, id).transpose())
        .collect()
}
