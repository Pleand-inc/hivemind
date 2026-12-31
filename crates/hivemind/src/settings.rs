use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::address::Address;
use crate::checked_repository::{CheckedRepository, WrittenRepository, repositories_in};
use crate::own_folder::OwnFolder;

#[derive(Clone, Copy, Debug)]
pub struct Entry {
    key: &'static str,
    form: &'static str,
}

const SERVER: Entry = Entry {
    key: "server",
    form: "an address that starts with https:// and has no user, no query and no fragment. An address that starts with http:// is taken for localhost, 127.0.0.1 and [::1] alone",
};
const FOLDER: Entry = Entry {
    key: "folder",
    form: "the full path of a folder, which starts with /",
};
const TAKE: Entry = Entry {
    key: "take",
    form: "true or false",
};
const CONCURRENT: Entry = Entry {
    key: "concurrent",
    form: "a whole number from 1 to 100",
};
const LOAD: Entry = Entry {
    key: "load",
    form: "a whole number from 1 to 1000",
};
const ANSWERS: Entry = Entry {
    key: "answers",
    form: "true or false",
};
const REMIND: Entry = Entry {
    key: "remind",
    form: "true or false",
};
const SIGNS: Entry = Entry {
    key: "signs",
    form: "true or false",
};
const AGENT: Entry = Entry {
    key: "agent",
    form: "a list of texts with at least one, such as [\"claude\", \"--bg\"]",
};
const SESSIONS: Entry = Entry {
    key: "sessions",
    form: "a list of texts with at least one, such as [\"claude\", \"agents\", \"--json\"]",
};
const STOP: Entry = Entry {
    key: "stop",
    form: "a list of texts with at least one, such as [\"claude\", \"stop\"]",
};
const CHECKS: Entry = Entry {
    key: "checks",
    form: "a list of at most 100 objects, each with \"organization\", the identifier of an organization, \"repository\", a name of letters, digits, dots, hyphens and underscores, \"folder\", the full path of a checkout of it, and, if you want, \"reads\", a list of full paths. No two are of one repository of one organization",
};

#[derive(Debug)]
pub enum Failure {
    NotRead(PathBuf, io::Error),
    NoObject(PathBuf, serde_json::Error),
    UnknownKey(PathBuf, String),
    MissingKey(PathBuf, Entry),
    AnotherForm(PathBuf, Entry),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(file, cause) => {
                write!(formatter, "{} could not be read: {cause}", file.display())
            }
            Self::NoObject(file, place) => write!(
                formatter,
                "{} is no object in JSON that can be used: see line {}, column {}.",
                file.display(),
                place.line(),
                place.column()
            ),
            Self::UnknownKey(file, key) => write!(
                formatter,
                "{} holds the key {key:?}, which hivemind does not know. It knows \"server\", \"folder\", \"take\", \"concurrent\", \"load\", \"answers\", \"remind\", \"signs\", \"agent\", \"sessions\", \"stop\" and \"checks\".",
                file.display()
            ),
            Self::MissingKey(file, entry) => write!(
                formatter,
                "{} lacks the key \"{}\". Its value is {}.",
                file.display(),
                entry.key,
                entry.form
            ),
            Self::AnotherForm(file, entry) => write!(
                formatter,
                "In {} the value of \"{}\" cannot be used. It has to be {}.",
                file.display(),
                entry.key,
                entry.form
            ),
        }
    }
}

#[derive(Debug)]
pub struct Program {
    pub name: String,
    pub arguments: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub enum SignsOfSessions {
    AreSent,
    AreOff,
}

#[derive(Debug)]
pub struct Settings {
    pub server: Address,
    pub folder: PathBuf,
    pub take: bool,
    pub concurrent: u64,
    pub load: u32,
    pub answers: bool,
    pub remind: bool,
    pub signs: SignsOfSessions,
    pub agent: Program,
    pub sessions: Program,
    pub stop: Program,
    pub checks: Vec<CheckedRepository>,
}

#[derive(Default, Deserialize)]
#[serde(untagged)]
enum Value<T> {
    OfItsForm(T),
    OfAnotherForm(IgnoredAny),
    #[default]
    #[serde(skip)]
    Missing,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Written {
    #[serde(default)]
    server: Value<String>,
    #[serde(default)]
    folder: Value<String>,
    #[serde(default)]
    take: Value<bool>,
    #[serde(default)]
    concurrent: Value<u64>,
    #[serde(default)]
    load: Value<u32>,
    #[serde(default)]
    answers: Value<bool>,
    #[serde(default)]
    remind: Value<bool>,
    #[serde(default)]
    signs: Value<bool>,
    #[serde(default)]
    agent: Value<Vec<String>>,
    #[serde(default)]
    sessions: Value<Vec<String>>,
    #[serde(default)]
    stop: Value<Vec<String>>,
    #[serde(default)]
    checks: Value<Vec<WrittenRepository>>,
    #[serde(flatten)]
    others: BTreeMap<String, Value<()>>,
}

impl<T> Value<T> {
    fn narrowed<U>(self, narrow: impl FnOnce(T) -> Option<U>) -> Value<U> {
        match self {
            Self::OfItsForm(value) => {
                narrow(value).map_or(Value::OfAnotherForm(IgnoredAny), Value::OfItsForm)
            }
            Self::OfAnotherForm(other) => Value::OfAnotherForm(other),
            Self::Missing => Value::Missing,
        }
    }

    fn given(self, entry: Entry, file: &Path) -> Result<Option<T>, Failure> {
        match self {
            Self::OfItsForm(value) => Ok(Some(value)),
            Self::OfAnotherForm(_) => Err(Failure::AnotherForm(file.to_owned(), entry)),
            Self::Missing => Ok(None),
        }
    }

    fn needed(self, entry: Entry, file: &Path) -> Result<T, Failure> {
        self.given(entry, file)?
            .ok_or_else(|| Failure::MissingKey(file.to_owned(), entry))
    }
}

fn full_path_in(text: &str) -> Option<PathBuf> {
    let path = Path::new(text);
    path.is_absolute().then(|| path.to_owned())
}

fn number_of_sessions_in(number: u64) -> Option<u64> {
    (1..=100).contains(&number).then_some(number)
}

fn load_in(number: u32) -> Option<u32> {
    (1..=1000).contains(&number).then_some(number)
}

fn program_in(words: Vec<String>) -> Option<Program> {
    let mut words = words.into_iter();
    words.next().map(|name| Program {
        name,
        arguments: words.collect(),
    })
}

fn claude_code_with(arguments: &[&str]) -> Program {
    Program {
        name: "claude".to_owned(),
        arguments: arguments.iter().map(|word| (*word).to_owned()).collect(),
    }
}

fn settings_in(written: Written, file: &Path) -> Result<Settings, Failure> {
    if let Some(key) = written.others.into_keys().next() {
        return Err(Failure::UnknownKey(file.to_owned(), key));
    }
    Ok(Settings {
        server: written
            .server
            .narrowed(|text| Address::of(&text))
            .needed(SERVER, file)?,
        folder: written
            .folder
            .narrowed(|text| full_path_in(&text))
            .needed(FOLDER, file)?,
        take: written.take.given(TAKE, file)?.unwrap_or(false),
        concurrent: written
            .concurrent
            .narrowed(number_of_sessions_in)
            .given(CONCURRENT, file)?
            .unwrap_or(1),
        load: written
            .load
            .narrowed(load_in)
            .given(LOAD, file)?
            .unwrap_or(2),
        answers: written.answers.given(ANSWERS, file)?.unwrap_or(false),
        remind: written.remind.given(REMIND, file)?.unwrap_or(true),
        signs: match written.signs.given(SIGNS, file)? {
            Some(true) | None => SignsOfSessions::AreSent,
            Some(false) => SignsOfSessions::AreOff,
        },
        agent: written
            .agent
            .narrowed(program_in)
            .given(AGENT, file)?
            .unwrap_or_else(|| claude_code_with(&["--bg"])),
        sessions: written
            .sessions
            .narrowed(program_in)
            .given(SESSIONS, file)?
            .unwrap_or_else(|| claude_code_with(&["agents", "--json"])),
        stop: written
            .stop
            .narrowed(program_in)
            .given(STOP, file)?
            .unwrap_or_else(|| claude_code_with(&["stop"])),
        checks: written
            .checks
            .narrowed(repositories_in)
            .given(CHECKS, file)?
            .unwrap_or_default(),
    })
}

#[must_use]
pub fn file_of(own: &OwnFolder) -> PathBuf {
    own.file("settings.json")
}

pub fn of_this_computer(own: &OwnFolder) -> Result<Settings, Failure> {
    let file = file_of(own);
    let bytes = fs::read(&file).map_err(|cause| Failure::NotRead(file.clone(), cause))?;
    let written =
        serde_json::from_slice(&bytes).map_err(|cause| Failure::NoObject(file.clone(), cause))?;
    settings_in(written, &file)
}
