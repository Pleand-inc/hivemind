use std::fmt;

use http::StatusCode;
use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::one_line::in_one_line;
use crate::own_folder::OwnFolder;
use crate::requests::{self, LONGEST_WAIT, Method, Request};
use crate::tell::{self, server_of_this_computer};

const DIGITS_OF_A_COMMIT: [usize; 2] = [40, 64];
const NAMES_THAT_LEAD_ELSEWHERE: [&str; 2] = [".", ".."];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository(String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch(String);

#[derive(Debug)]
pub enum Failure {
    NothingSent(tell::Unsent),
    NotAnswered(requests::Failure),
    NotKnown,
    NoCommit,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Answer {
    commit: String,
    #[serde(flatten)]
    _others: IgnoredAny,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingSent(cause) => write!(
                formatter,
                "Nothing was sent. {}",
                in_one_line(&cause.to_string())
            ),
            Self::NotAnswered(cause) => write!(
                formatter,
                "The newest commit was not read. {}",
                in_one_line(&cause.to_string())
            ),
            Self::NotKnown => formatter.write_str("The server knows no commit of this branch."),
            Self::NoCommit => formatter.write_str(
                "The newest commit was not read. The \"commit\" that the server gave is not 40 or 64 hexadecimal digits in lower case.",
            ),
        }
    }
}

const fn stands_in_a_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')
}

fn is_a_name(text: &str) -> bool {
    !text.is_empty()
        && !NAMES_THAT_LEAD_ELSEWHERE.contains(&text)
        && text.bytes().all(stands_in_a_name)
}

fn encoded(byte: u8) -> String {
    if stands_in_a_name(byte) || byte == b'~' {
        char::from(byte).to_string()
    } else {
        format!("%{byte:02X}")
    }
}

fn is_a_commit(text: &str) -> bool {
    DIGITS_OF_A_COMMIT.contains(&text.len())
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

impl Repository {
    #[must_use]
    pub fn of(text: &str) -> Option<Self> {
        let (owner, name) = text.split_once('/')?;
        (is_a_name(owner) && is_a_name(name)).then(|| Self(text.to_owned()))
    }
}

impl Branch {
    #[must_use]
    pub fn of(text: &str) -> Option<Self> {
        let leads_elsewhere = text.is_empty() || NAMES_THAT_LEAD_ELSEWHERE.contains(&text);
        (!leads_elsewhere).then(|| Self(text.to_owned()))
    }

    fn path_in(&self, repository: &Repository) -> String {
        let name: String = self.0.bytes().map(encoded).collect();
        format!("/repositories/{}/branches/{name}", repository.0)
    }
}

pub fn of_the_branch(
    branch: &Branch,
    repository: &Repository,
    own: &OwnFolder,
) -> Result<String, Failure> {
    let mut server = server_of_this_computer(own).map_err(Failure::NothingSent)?;
    let request = Request {
        method: Method::Get,
        path: branch.path_in(repository),
    };
    let answer = server
        .whole_answer_to(request, LONGEST_WAIT)
        .map_err(Failure::NotAnswered)?;
    match answer.status {
        StatusCode::OK => {
            let Answer { commit, .. } = answer.read().map_err(Failure::NotAnswered)?;
            is_a_commit(&commit)
                .then_some(commit)
                .ok_or(Failure::NoCommit)
        }
        StatusCode::NOT_FOUND => Err(Failure::NotKnown),
        status => Err(Failure::NotAnswered(requests::Failure::AnotherStatus(
            status,
        ))),
    }
}
