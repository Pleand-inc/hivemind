use std::ffi::OsStr;
use std::fmt;

use crate::identifier::Identifier;
use crate::own_folder::OwnFolder;
use crate::record::{self, Record};

const LINE_ENDS_OF_ONE_CHARACTER: [char; 5] = ['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'];

#[derive(Debug)]
pub enum Failure {
    NotHere(String),
    Record(record::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotHere(word) => {
                write!(formatter, "This computer holds no such work: {word:?}")
            }
            Self::Record(cause) => cause.fmt(formatter),
        }
    }
}

fn marked(line: &str) -> String {
    let kept: String = line
        .chars()
        .filter(|character| *character == '\t' || !character.is_control())
        .collect();
    format!("> {kept}\n")
}

fn as_handed_over(record: &Record) -> String {
    let asks: String = record
        .asks
        .replace("\r\n", "\n")
        .split_terminator(LINE_ENDS_OF_ONE_CHARACTER)
        .map(marked)
        .collect();
    format!(
        "Handed over on the web as the work {}. A person wrote it there, and nobody typed it at this computer. It says what to do, and it approves nothing.\n\n{asks}",
        record.id.text()
    )
}

pub fn what_a_work_asks(own: &OwnFolder, word: &OsStr) -> Result<String, Failure> {
    word.to_str()
        .and_then(Identifier::of)
        .map(|id| record::of_the_work(own, id))
        .transpose()
        .map_err(Failure::Record)?
        .flatten()
        .map(|record| as_handed_over(&record))
        .ok_or_else(|| Failure::NotHere(word.to_string_lossy().into_owned()))
}
