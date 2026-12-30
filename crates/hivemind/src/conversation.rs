use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, ErrorKind};
use std::path::{Path, PathBuf};

use crate::identifier::Identifier;
use crate::message_of_a_person::MessagesOfAPerson;
use crate::one_line::in_one_line;

const FOLDERS_OF_CONVERSATIONS: &str = "projects";

#[derive(Debug)]
pub enum Failure {
    NoConversation(PathBuf),
    NotRead(PathBuf, io::Error),
}

pub struct Conversation {
    folders: PathBuf,
    file: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoConversation(folders) => write!(
                formatter,
                "No conversation of this session was found in {}, so nobody can tell what a person wrote in it.",
                in_one_line(&folders.display().to_string())
            ),
            Self::NotRead(path, cause) => write!(
                formatter,
                "The conversation of this session could not be read: {}: {cause}",
                in_one_line(&path.display().to_string())
            ),
        }
    }
}

fn with_single_spaces(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

const fn is_of_a_run(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '-'
}

fn is_inside_a_run(before: Option<char>, after: Option<char>) -> bool {
    before.is_some_and(is_of_a_run) && after.is_some_and(is_of_a_run)
}

fn holds_without_cutting_a_run(text: &str, words: &str) -> bool {
    !words.is_empty()
        && text
            .char_indices()
            .filter_map(|(place, _)| text.split_at_checked(place))
            .any(|(before, from_here)| {
                from_here.strip_prefix(words).is_some_and(|after| {
                    !is_inside_a_run(before.chars().next_back(), words.chars().next())
                        && !is_inside_a_run(words.chars().next_back(), after.chars().next())
                })
            })
}

fn file_at(path: &Path) -> io::Result<Option<File>> {
    match File::open(path) {
        Ok(file) => Ok(Some(file)),
        Err(cause) if matches!(cause.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(None)
        }
        Err(cause) => Err(cause),
    }
}

fn a_message_holds(file: File, words: &str) -> io::Result<bool> {
    let mut lines = BufReader::new(file);
    let mut messages = MessagesOfAPerson::default();
    let mut line = Vec::new();
    while lines.read_until(b'\n', &mut line)? > 0 {
        let holds_them = messages
            .texts_that_count_in(&line)
            .iter()
            .any(|text| holds_without_cutting_a_run(&with_single_spaces(text), words));
        if holds_them {
            return Ok(true);
        }
        line.clear();
    }
    Ok(false)
}

impl Conversation {
    #[must_use]
    pub fn of(session: &Identifier, folder_of_claude_code: &Path) -> Self {
        Self {
            folders: folder_of_claude_code.join(FOLDERS_OF_CONVERSATIONS),
            file: format!("{}.jsonl", session.text()),
        }
    }

    fn places(&self) -> Result<Vec<PathBuf>, Failure> {
        let not_read = |cause| Failure::NotRead(self.folders.clone(), cause);
        match fs::read_dir(&self.folders) {
            Ok(folders) => folders
                .map(|folder| Ok(folder.map_err(not_read)?.path().join(&self.file)))
                .collect(),
            Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(cause) => Err(not_read(cause)),
        }
    }

    pub fn holds(&self, words: &str) -> Result<bool, Failure> {
        let words = with_single_spaces(words);
        let mut was_read = false;
        let mut not_read = None;
        for path in self.places()? {
            let looked = file_at(&path)
                .and_then(|file| file.map(|file| a_message_holds(file, &words)).transpose());
            match looked {
                Ok(Some(true)) => return Ok(true),
                Ok(Some(false)) => was_read = true,
                Ok(None) => {}
                Err(cause) => not_read = Some(Failure::NotRead(path, cause)),
            }
        }
        match not_read {
            Some(failure) => Err(failure),
            None if was_read => Ok(false),
            None => Err(Failure::NoConversation(self.folders.clone())),
        }
    }
}
