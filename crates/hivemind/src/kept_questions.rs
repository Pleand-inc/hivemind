use std::fmt;
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::identifier::Identifier;
use crate::moment::millisecond_of;
use crate::own_folder::{self, OwnFolder};

const FOLDER: &str = "questions";
const LOCK_OF_THE_FILES: &str = "files.lock";
const LONGEST_WAIT_FOR_A_FIRST_WRITING: Duration = Duration::from_secs(10);
const LONGEST_WAIT_FOR_A_CHANGE: Duration = Duration::from_secs(1);

#[derive(Debug)]
pub enum Failure {
    NotLocked(own_folder::Failure),
    IsLocked(PathBuf),
    NotRead(PathBuf, io::Error),
    AnotherForm(PathBuf, serde_json::Error),
    NotPutIntoJson(serde_json::Error),
    NotKept(own_folder::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocked(cause) | Self::NotKept(cause) => cause.fmt(formatter),
            Self::IsLocked(file) => write!(
                formatter,
                "Another process of hivemind holds {}.",
                file.display()
            ),
            Self::NotRead(file, cause) => {
                write!(formatter, "{} could not be read: {cause}", file.display())
            }
            Self::AnotherForm(file, place) => write!(
                formatter,
                "{} holds no question that hivemind can read: see line {}, column {}.",
                file.display(),
                place.line(),
                place.column()
            ),
            Self::NotPutIntoJson(cause) => write!(
                formatter,
                "What is kept of the question could not be put into JSON: {cause}"
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Open,
    Allowed,
    Denied,
    Ran,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ToldEnd {
    Allow,
    Deny,
    Null,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct KeptQuestion {
    pub digest: String,
    pub asked: u64,
    pub state: State,
    pub calls: Vec<String>,
    pub told: Option<ToldEnd>,
}

pub struct QuestionsOfAWork {
    files: OwnFolder,
}

pub struct QuestionOfThisHook {
    pub id: Identifier,
    questions: QuestionsOfAWork,
    _lock_of_the_hook: File,
}

fn file_of(id: &Identifier) -> String {
    format!("{}.json", id.text())
}

fn lock_of_the_hook_of(id: &Identifier) -> String {
    format!("{}.lock", id.text())
}

impl QuestionsOfAWork {
    #[must_use]
    pub fn on_this_computer(own: &OwnFolder, work: &Identifier) -> Self {
        Self {
            files: own.folder(FOLDER).folder(work.text()),
        }
    }

    fn lock_within(&self, longest_wait: Duration) -> Result<File, Failure> {
        self.files
            .lock_within(longest_wait, LOCK_OF_THE_FILES)
            .map_err(Failure::NotLocked)?
            .ok_or_else(|| Failure::IsLocked(self.files.file(LOCK_OF_THE_FILES)))
    }

    pub fn lock_for_a_change(&self) -> Result<File, Failure> {
        self.lock_within(LONGEST_WAIT_FOR_A_CHANGE)
    }

    pub fn read(&self, id: &Identifier) -> Result<KeptQuestion, Failure> {
        let file = self.files.file(&file_of(id));
        let bytes = match fs::read(&file) {
            Ok(bytes) => bytes,
            Err(cause) => return Err(Failure::NotRead(file, cause)),
        };
        serde_json::from_slice(&bytes).map_err(|place| Failure::AnotherForm(file, place))
    }

    pub fn write(&self, id: &Identifier, question: &KeptQuestion) -> Result<(), Failure> {
        let bytes = serde_json::to_vec(question).map_err(Failure::NotPutIntoJson)?;
        self.files
            .write(&file_of(id), &bytes)
            .map_err(Failure::NotKept)
    }

    pub fn open_one_with(self, digest: String) -> Result<QuestionOfThisHook, Failure> {
        let id = Identifier::made_at_random();
        let lock = lock_of_the_hook_of(&id);
        let lock_of_the_hook = self
            .files
            .lock_unless_held(&lock)
            .map_err(Failure::NotLocked)?
            .ok_or_else(|| Failure::IsLocked(self.files.file(&lock)))?;
        let _held_until_it_is_written = self.lock_within(LONGEST_WAIT_FOR_A_FIRST_WRITING)?;
        let question = KeptQuestion {
            digest,
            asked: millisecond_of(SystemTime::now()),
            state: State::Open,
            calls: Vec::new(),
            told: None,
        };
        self.write(&id, &question)?;
        Ok(QuestionOfThisHook {
            id,
            questions: self,
            _lock_of_the_hook: lock_of_the_hook,
        })
    }
}

impl QuestionOfThisHook {
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.questions
            .read(&self.id)
            .is_ok_and(|question| question.state == State::Open)
    }

    pub fn end_as(&self, state: State) -> Result<(), Failure> {
        let question = self.questions.read(&self.id)?;
        self.questions
            .write(&self.id, &KeptQuestion { state, ..question })
    }

    pub fn while_no_other_changes_it<T>(&self, act: impl FnOnce() -> Option<T>) -> Option<T> {
        let held_until_the_end = self.questions.lock_for_a_change();
        let another_changes_it = matches!(held_until_the_end, Err(Failure::IsLocked(_)));
        if another_changes_it { None } else { act() }
    }
}
