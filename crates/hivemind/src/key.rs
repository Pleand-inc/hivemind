use std::fmt;
use std::fs;
use std::io::{self, ErrorKind, IsTerminal, Read};
use std::path::PathBuf;

use crate::own_folder::{self, OwnFolder};

pub const COMMAND_THAT_SETS_IT: &str = "<a command that prints the key> | hivemind key set";
const FILE: &str = "key";
const LONGEST_KEY: usize = 4096;
const LONGEST_KEY_WITH_A_LINE_END: u64 = 4098;
const WHAT_A_KEY_IS: &str = "A key is 1 to 4,096 characters of ASCII without a space";

#[derive(Debug)]
pub enum Failure {
    InputIsATerminal,
    InputNotRead(io::Error),
    InputIsNoKey,
    NotKept(own_folder::Failure),
    NotSet(PathBuf),
    NotRead(PathBuf, io::Error),
    FileHoldsNoKey(PathBuf),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputIsATerminal => write!(
                formatter,
                "The key is not typed at a terminal, which would show it. Pipe it in: {COMMAND_THAT_SETS_IT}"
            ),
            Self::InputNotRead(cause) => write!(formatter, "The key could not be read: {cause}"),
            Self::InputIsNoKey => write!(
                formatter,
                "The input is no key, and nothing was changed. {WHAT_A_KEY_IS}."
            ),
            Self::NotKept(cause) => write!(formatter, "The key was not kept. {cause}"),
            Self::NotSet(file) => write!(
                formatter,
                "No key is set: there is no {}. Pipe one in: {COMMAND_THAT_SETS_IT}",
                file.display()
            ),
            Self::NotRead(file, cause) => {
                write!(formatter, "{} could not be read: {cause}", file.display())
            }
            Self::FileHoldsNoKey(file) => write!(
                formatter,
                "{} holds no key. {WHAT_A_KEY_IS}.",
                file.display()
            ),
        }
    }
}

pub struct Key(String);

impl Key {
    fn of(input: &[u8]) -> Option<Self> {
        let line = input.strip_suffix(b"\n").unwrap_or(input);
        let key = line.strip_suffix(b"\r").unwrap_or(line);
        ((1..=LONGEST_KEY).contains(&key.len()) && key.iter().all(u8::is_ascii_graphic))
            .then(|| Self(key.iter().copied().map(char::from).collect()))
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}

pub fn set(own: &OwnFolder, input: impl Read + IsTerminal) -> Result<(), Failure> {
    if input.is_terminal() {
        return Err(Failure::InputIsATerminal);
    }
    let mut given = Vec::new();
    input
        .take(LONGEST_KEY_WITH_A_LINE_END + 1)
        .read_to_end(&mut given)
        .map_err(Failure::InputNotRead)?;
    let key = Key::of(&given).ok_or(Failure::InputIsNoKey)?;
    own.write(FILE, key.text().as_bytes())
        .map_err(Failure::NotKept)
}

pub fn of_this_computer(own: &OwnFolder) -> Result<Key, Failure> {
    let file = own.file(FILE);
    match fs::read(&file) {
        Ok(bytes) => Key::of(&bytes).ok_or(Failure::FileHoldsNoKey(file)),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Err(Failure::NotSet(file)),
        Err(cause) => Err(Failure::NotRead(file, cause)),
    }
}
