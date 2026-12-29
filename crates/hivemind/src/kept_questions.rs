use std::fmt;
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::decision::Decision;
use crate::identifier::Identifier;
use crate::moment::millisecond_of;
use crate::own_folder::{self, LockThatWasMade, OwnFolder, unfinished};

const FOLDER: &str = "questions";
const LOCK_OF_THE_FILES: &str = "files.lock";
const LONGEST_WAIT_FOR_A_FIRST_WRITING: Duration = Duration::from_secs(10);
const LONGEST_WAIT_FOR_A_CHANGE: Duration = Duration::from_secs(1);
const END_OF_THE_NAME_OF_A_FILE: &str = ".json";
const END_OF_THE_NAME_OF_A_LOCK: &str = ".lock";

#[derive(Debug)]
pub enum Failure {
    NotListed(own_folder::Failure),
    NotLocked(own_folder::Failure),
    IsLocked(PathBuf),
    NotRead(PathBuf, io::Error),
    AnotherForm(PathBuf, serde_json::Error),
    NotPutIntoJson(serde_json::Error),
    NotKept(own_folder::Failure),
    NotRemoved(own_folder::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotListed(cause)
            | Self::NotLocked(cause)
            | Self::NotKept(cause)
            | Self::NotRemoved(cause) => cause.fmt(formatter),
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

impl ToldEnd {
    #[must_use]
    pub const fn handed_over(self) -> Option<Decision> {
        match self {
            Self::Allow => Some(Decision::Allow),
            Self::Deny => Some(Decision::Deny),
            Self::Null => None,
        }
    }
}

impl KeptQuestion {
    const fn end(&self) -> ToldEnd {
        match self.state {
            State::Allowed => ToldEnd::Allow,
            State::Denied if self.calls.is_empty() => ToldEnd::Deny,
            State::Denied | State::Open | State::Ran => ToldEnd::Null,
        }
    }

    #[must_use]
    pub fn end_to_tell_after(&self, told: Option<ToldEnd>) -> Option<ToldEnd> {
        let end = self.end();
        match told {
            None => Some(end),
            Some(ToldEnd::Deny) if end == ToldEnd::Null => Some(end),
            Some(ToldEnd::Allow | ToldEnd::Deny | ToldEnd::Null) => None,
        }
    }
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
    format!("{}{END_OF_THE_NAME_OF_A_FILE}", id.text())
}

fn lock_of_the_hook_of(id: &Identifier) -> String {
    format!("{}{END_OF_THE_NAME_OF_A_LOCK}", id.text())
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

    fn ids_with(&self, end_of_a_name: &str) -> Result<Vec<Identifier>, Failure> {
        let names = self.files.names().map_err(Failure::NotListed)?;
        Ok(names
            .iter()
            .filter_map(|name| Identifier::of(name.to_str()?.strip_suffix(end_of_a_name)?))
            .collect())
    }

    pub fn ids(&self) -> Result<Vec<Identifier>, Failure> {
        self.ids_with(END_OF_THE_NAME_OF_A_FILE)
    }

    #[must_use]
    pub fn may_have_its_hook(&self, id: &Identifier) -> bool {
        self.files
            .holds_a_lock(&lock_of_the_hook_of(id))
            .unwrap_or(true)
    }

    pub fn write_down_as_told(&self, id: &Identifier, end: ToldEnd) -> Result<(), Failure> {
        let _held_until_it_is_written = self.lock_for_a_change()?;
        let mut question = self.read(id)?;
        question.told = Some(end);
        self.write(id, &question)
    }

    fn remove_the_one(&self, id: &Identifier) -> Result<(), Failure> {
        [
            unfinished(&file_of(id)),
            file_of(id),
            lock_of_the_hook_of(id),
        ]
        .iter()
        .try_for_each(|name| self.files.remove(name))
        .map_err(Failure::NotRemoved)
    }

    pub fn remove_those_whose_hook_ended(&self) -> Result<(), Failure> {
        let _held_until_the_end = match self
            .files
            .lock_that_was_made(LONGEST_WAIT_FOR_A_CHANGE, LOCK_OF_THE_FILES)
            .map_err(Failure::NotLocked)?
        {
            LockThatWasMade::Taken(lock) => lock,
            LockThatWasMade::IsHeld => {
                return Err(Failure::IsLocked(self.files.file(LOCK_OF_THE_FILES)));
            }
            LockThatWasMade::IsGone => return Ok(()),
        };
        let (with_their_hook, ended): (Vec<_>, Vec<_>) = self
            .ids_with(END_OF_THE_NAME_OF_A_LOCK)?
            .into_iter()
            .partition(|id| self.may_have_its_hook(id));
        ended.iter().try_for_each(|id| self.remove_the_one(id))?;
        if !with_their_hook.is_empty() {
            return Ok(());
        }
        self.files
            .remove(LOCK_OF_THE_FILES)
            .and_then(|()| self.files.remove_itself_when_it_is_empty())
            .map_err(Failure::NotRemoved)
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
