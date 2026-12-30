use std::fmt;
use std::fs;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::identifier::Identifier;
use crate::own_folder::{self, OwnFolder, finished};
use crate::process::Process;

const FOLDER: &str = "cleared";
const MOST_IN_ONE_FOLLOWING: usize = 50;

#[derive(Debug)]
pub enum Failure {
    NotPutIntoJson(serde_json::Error),
    NotKept(own_folder::Failure),
    NotListed(own_folder::Failure),
    NotRemoved(own_folder::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotPutIntoJson(cause) => write!(
                formatter,
                "The note of the cleared session could not be put into JSON: {cause}"
            ),
            Self::NotKept(cause) | Self::NotListed(cause) | Self::NotRemoved(cause) => {
                cause.fmt(formatter)
            }
        }
    }
}

#[derive(Debug)]
pub struct Note {
    pub session: Identifier,
    process: Process,
    written_at: SystemTime,
}

#[derive(Deserialize, Serialize)]
struct Written {
    session: String,
    #[serde(flatten)]
    process: Process,
}

struct FileOfANote {
    name: String,
    number: u32,
    began: u64,
    session: Identifier,
}

fn name_of_the_file(process: &Process, session: &Identifier) -> String {
    format!("{}-{}-{}", process.number, process.began, session.text())
}

fn number_in<T: std::str::FromStr>(part: &str) -> Option<T> {
    part.parse().ok()
}

impl Note {
    fn name_of_its_file(&self) -> String {
        name_of_the_file(&self.process, &self.session)
    }
}

impl FileOfANote {
    fn with_the_name(name: &str) -> Option<Self> {
        let (number, rest) = finished(name).split_once('-')?;
        let (began, session) = rest.split_once('-')?;
        Some(Self {
            name: name.to_owned(),
            number: number_in(number)?,
            began: number_in(began)?,
            session: Identifier::of(session)?,
        })
    }

    fn time_of_the_writing(&self, own: &OwnFolder) -> Option<SystemTime> {
        fs::metadata(own.folder(FOLDER).file(&self.name))
            .and_then(|file| file.modified())
            .ok()
    }

    fn note(&self, own: &OwnFolder) -> Option<Note> {
        let written_at = self.time_of_the_writing(own)?;
        let bytes = fs::read(own.folder(FOLDER).file(&self.name)).ok()?;
        let written: Written = serde_json::from_slice(&bytes).ok()?;
        let note = Note {
            session: Identifier::of(&written.session)?,
            process: written.process,
            written_at,
        };
        (note.name_of_its_file() == self.name).then_some(note)
    }

    fn is_of_a_process_that_is_gone(&self, own: &OwnFolder) -> bool {
        self.note(own).map_or_else(
            || {
                Process::with_the_number(self.number)
                    .is_none_or(|process| process.began != self.began)
            },
            |note| !note.process.is_there(),
        )
    }

    fn is_removed(&self, own: &OwnFolder) -> Result<(), Failure> {
        own.folder(FOLDER)
            .remove(&self.name)
            .map_err(Failure::NotRemoved)
    }
}

fn files_of_notes(own: &OwnFolder) -> Result<Vec<FileOfANote>, Failure> {
    let names = own.folder(FOLDER).names().map_err(Failure::NotListed)?;
    Ok(names
        .iter()
        .filter_map(|name| FileOfANote::with_the_name(name.to_str()?))
        .collect())
}

fn take_away_those(own: &OwnFolder, is_one: impl Fn(&FileOfANote) -> bool) -> Result<(), Failure> {
    files_of_notes(own)?
        .iter()
        .filter(|file| is_one(file))
        .map(|file| file.is_removed(own))
        .fold(Ok(()), Result::and)
}

pub fn keep(own: &OwnFolder, process: Process, session: &Identifier) -> Result<(), Failure> {
    let name = name_of_the_file(&process, session);
    let written = Written {
        session: session.text().to_owned(),
        process,
    };
    let bytes = serde_json::to_vec(&written).map_err(Failure::NotPutIntoJson)?;
    own.folder(FOLDER)
        .write(&name, &bytes)
        .map_err(Failure::NotKept)
}

pub fn take_away_those_of(session: &Identifier, own: &OwnFolder) -> Result<(), Failure> {
    take_away_those(own, |file| file.session == *session)
}

pub fn take_away_those_of_processes_that_are_gone(own: &OwnFolder) -> Result<(), Failure> {
    take_away_those(own, |file| file.is_of_a_process_that_is_gone(own))
}

pub fn take_away(notes: &[Note], own: &OwnFolder) -> Result<(), Failure> {
    let is_as_it_was_read = |file: &FileOfANote| {
        let written_at = file.time_of_the_writing(own);
        notes
            .iter()
            .any(|note| note.name_of_its_file() == file.name && Some(note.written_at) == written_at)
    };
    take_away_those(own, is_as_it_was_read)
}

pub fn that_a_following_names(
    later: &Identifier,
    process: &Process,
    own: &OwnFolder,
) -> Result<Vec<Note>, Failure> {
    let mut notes: Vec<_> = files_of_notes(own)?
        .iter()
        .filter_map(|file| file.note(own))
        .filter(|note| note.process == *process && note.session != *later)
        .collect();
    notes.sort_unstable_by_key(|note| note.written_at);
    let too_many = notes.len().saturating_sub(MOST_IN_ONE_FOLLOWING);
    Ok(notes.split_off(too_many))
}
