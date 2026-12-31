use std::fmt;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::checked_repository::NamedRepository;
use crate::identifier::Identifier;

pub const KIND: &str = "check";
const THE_CHECKOUT: &str = ".";
const LENGTHS_OF_A_COMMIT: [usize; 2] = [40, 64];
const SECONDS_OF_A_COMMAND: std::ops::RangeInclusive<u64> = 1..=3600;

#[derive(Clone, Copy, Debug)]
pub enum Failure {
    Kind,
    Id,
    Organization,
    Command,
    Parts,
    Bundle,
    Time,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Kind => "\"kind\" is not \"check\"",
            Self::Id => "\"id\" is no UUID in lower case with its four hyphens",
            Self::Organization => "\"organization\" is no UUID in lower case with its four hyphens",
            Self::Command => "\"command\" names no program",
            Self::Parts => "\"parts\" names no commit of the checkout and of paths within it",
            Self::Bundle => "\"bundle\" is no text in Base64",
            Self::Time => "\"endsAfterSeconds\" is no whole number from 1 to 3600",
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct Part {
    pub path: String,
    pub commit: String,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Debug)]
pub struct Check {
    pub id: Identifier,
    pub name: NamedRepository,
    pub command: Vec<String>,
    pub parts: Vec<Part>,
    pub bundle: Option<Vec<u8>>,
    pub time: Duration,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
pub struct GivenCheck {
    id: String,
    kind: String,
    organization: String,
    repository: String,
    command: Vec<String>,
    parts: Vec<Part>,
    #[serde(deserialize_with = "Option::deserialize")]
    bundle: Option<String>,
    #[serde(rename = "endsAfterSeconds")]
    ends_after_seconds: u64,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
pub struct AnswerToAnAsk {
    #[serde(deserialize_with = "Option::deserialize")]
    pub work: Option<GivenCheck>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

fn is_a_commit(text: &str) -> bool {
    LENGTHS_OF_A_COMMIT.contains(&text.len())
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_a_path_within_the_checkout(path: &str) -> bool {
    path.split('/')
        .all(|name| !["", ".", ".."].contains(&name) && !name.contains('\0'))
}

fn are_the_parts_of_a_checkout(parts: &[Part]) -> bool {
    let Some((first, others)) = parts.split_first() else {
        return false;
    };
    let each_path_is_named_once = others.iter().enumerate().all(|(index, part)| {
        others
            .iter()
            .take(index)
            .all(|before| before.path != part.path)
    });
    first.path == THE_CHECKOUT
        && others
            .iter()
            .all(|part| is_a_path_within_the_checkout(&part.path))
        && each_path_is_named_once
        && parts.iter().all(|part| is_a_commit(&part.commit))
}

fn bytes_of_the_bundle(text: Option<String>) -> Result<Option<Vec<u8>>, Failure> {
    let Some(text) = text else {
        return Ok(None);
    };
    match STANDARD.decode(text) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(_) => Err(Failure::Bundle),
    }
}

impl GivenCheck {
    pub fn read(self) -> Result<Check, Failure> {
        if self.kind != KIND {
            return Err(Failure::Kind);
        }
        if self.command.first().is_none_or(String::is_empty) {
            return Err(Failure::Command);
        }
        if !are_the_parts_of_a_checkout(&self.parts) {
            return Err(Failure::Parts);
        }
        if !SECONDS_OF_A_COMMAND.contains(&self.ends_after_seconds) {
            return Err(Failure::Time);
        }
        Ok(Check {
            id: Identifier::of(&self.id).ok_or(Failure::Id)?,
            name: NamedRepository {
                organization: Identifier::of(&self.organization).ok_or(Failure::Organization)?,
                repository: self.repository,
            },
            command: self.command,
            parts: self.parts,
            bundle: bytes_of_the_bundle(self.bundle)?,
            time: Duration::from_secs(self.ends_after_seconds),
        })
    }
}
