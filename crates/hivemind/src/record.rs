use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::identifier::Identifier;
use crate::list_of_sessions::Session;
use crate::own_folder::{self, OwnFolder};
use crate::process::Process;
use crate::requests::{Reason, Step};
use crate::steps::Steps;

const FOLDER: &str = "works";
const END_OF_A_NAME: &str = ".json";

#[derive(Debug)]
pub enum Failure {
    NotHere(String),
    NotRead(PathBuf, io::Error),
    AnotherForm(PathBuf, serde_json::Error),
    OfAnotherWork(PathBuf),
    NotPutIntoJson(serde_json::Error),
    NotKept(own_folder::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotHere(word) => {
                write!(formatter, "This computer holds no such work: {word:?}")
            }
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: Identifier,
    pub asks: String,
    pub state: State,
    pub told: bool,
    pub session: Option<Session>,
    pub steps: Steps,
}

#[derive(Debug, Default)]
pub struct AllRecords {
    pub read: Vec<Record>,
    pub unread: Vec<Failure>,
}

#[derive(Deserialize, Serialize)]
struct Written {
    id: String,
    asks: String,
    state: State,
    told: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    session: Option<Session>,
    #[serde(default)]
    steps: Steps,
}

impl AllRecords {
    #[must_use]
    pub fn name_as_a_session(&self, process: &Process) -> bool {
        self.read
            .iter()
            .filter_map(|record| record.session.as_ref())
            .any(|session| session.process == *process)
    }

    #[must_use]
    pub fn works_whose_sessions_are_at_work(&self) -> Vec<Identifier> {
        self.read
            .iter()
            .filter(|record| record.has_a_session_at_work())
            .map(|record| record.id.clone())
            .collect()
    }
}

fn file_name(id: &Identifier) -> String {
    format!("{}{END_OF_A_NAME}", id.text())
}

fn identifier_in(file_name: &str) -> Option<Identifier> {
    Identifier::of(file_name.strip_suffix(END_OF_A_NAME)?)
}

impl Record {
    #[must_use]
    pub const fn step_of_the_start(&self) -> Step {
        match self.state {
            State::Starting => Step::StartFailed(Reason::OutcomeUnknown),
            State::Started => Step::SessionStarted,
            State::Failed(reason) => Step::StartFailed(reason),
        }
    }

    #[must_use]
    pub const fn may_have_a_session(&self) -> bool {
        match self.state {
            State::Starting | State::Started | State::Failed(Reason::OutcomeUnknown) => true,
            State::Failed(Reason::AgentNotStarted | Reason::AgentFailed | Reason::HoldTooShort) => {
                false
            }
        }
    }

    #[must_use]
    pub fn has_a_session_at_work(&self) -> bool {
        self.session.is_some() && !self.steps.hold_an_end_of_the_session()
    }

    #[must_use]
    pub fn first_step_that_waits(&self) -> Option<Step> {
        if self.told {
            self.steps
                .first_that_waits()
                .cloned()
                .map(Step::OfTheSession)
        } else {
            Some(self.step_of_the_start())
        }
    }

    #[must_use]
    pub fn with_the_first_step_that_waits_told(&self) -> Self {
        let mut record = self.clone();
        if record.told {
            record.steps.count_the_first_that_waits_as_told();
        } else {
            record.told = true;
        }
        record
    }

    #[must_use]
    pub fn with_each_step_waiting(mut self) -> Self {
        self.told = false;
        self.steps.count_each_as_waiting();
        self
    }

    pub fn write(&self, own: &OwnFolder) -> Result<(), Failure> {
        let written = Written {
            id: self.id.text().to_owned(),
            asks: self.asks.clone(),
            state: self.state,
            told: self.told,
            session: self.session.clone(),
            steps: self.steps.clone(),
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
        session: written.session,
        steps: written.steps,
    }))
}

pub fn called(own: &OwnFolder, word: &OsStr) -> Result<Record, Failure> {
    word.to_str()
        .and_then(Identifier::of)
        .map(|id| of_the_work(own, id))
        .transpose()?
        .flatten()
        .ok_or_else(|| Failure::NotHere(word.to_string_lossy().into_owned()))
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

pub fn all(own: &OwnFolder) -> Result<AllRecords, Failure> {
    let works = own.folder(FOLDER);
    let mut names =
        names_in(works.path()).map_err(|cause| Failure::NotRead(works.path().to_owned(), cause))?;
    names.sort_unstable();
    let mut all = AllRecords::default();
    for id in names
        .iter()
        .filter_map(|name| identifier_in(name.to_str()?))
    {
        match of_the_work(own, id) {
            Ok(record) => all.read.extend(record),
            Err(cause) => all.unread.push(cause),
        }
    }
    Ok(all)
}
