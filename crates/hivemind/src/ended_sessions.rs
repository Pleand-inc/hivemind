use std::fs;

use crate::identifier::Identifier;
use crate::own_folder::{Failure, OwnFolder};
use crate::process::Process;

const FOLDER: &str = "ended";

fn name_of_the_note(process: &Process) -> String {
    format!("{}-{}", process.number, process.began)
}

fn session_named_in(name: &str, own: &OwnFolder) -> Option<Identifier> {
    let text = fs::read_to_string(own.folder(FOLDER).file(name)).ok()?;
    Identifier::of(&text)
}

pub fn keep(own: &OwnFolder, process: &Process, session: &Identifier) -> Result<(), Failure> {
    own.folder(FOLDER)
        .write(&name_of_the_note(process), session.text().as_bytes())
}

#[must_use]
pub fn that_ended_in(process: &Process, own: &OwnFolder) -> Option<Identifier> {
    session_named_in(&name_of_the_note(process), own)
}

pub fn take_away_that_of(process: &Process, own: &OwnFolder) -> Result<(), Failure> {
    own.folder(FOLDER).remove(&name_of_the_note(process))
}

pub fn take_away_those_of(session: &Identifier, own: &OwnFolder) -> Result<(), Failure> {
    let folder = own.folder(FOLDER);
    folder
        .names()?
        .iter()
        .filter_map(|name| name.to_str())
        .filter(|name| session_named_in(name, own).as_ref() == Some(session))
        .map(|name| folder.remove(name))
        .fold(Ok(()), Result::and)
}
