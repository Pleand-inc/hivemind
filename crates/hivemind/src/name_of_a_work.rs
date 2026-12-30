use std::fmt;

use serde::Deserialize;

use crate::identifier::Identifier;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameOfAWork(String);

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(try_from = "String")]
pub struct NameInTheRecord(String);

#[derive(Debug)]
pub enum Failure {
    AnotherForm,
    AnIdentifier(Identifier),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AnotherForm => formatter.write_str(
                "This word is no name of a work. A name is one or more lower-case letters from a to z, digits and hyphens.",
            ),
            Self::AnIdentifier(id) => write!(
                formatter,
                "{} is the identifier of a work that was handed over, and no name. `hivemind work link`, `hivemind work complete` and `hivemind work fail` take it, and `hivemind work list` shows the names.",
                id.text()
            ),
        }
    }
}

#[must_use]
pub fn is_written_as_a_name(word: &str) -> bool {
    !word.is_empty()
        && word
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

impl TryFrom<String> for NameInTheRecord {
    type Error = Failure;

    fn try_from(name: String) -> Result<Self, Failure> {
        if is_written_as_a_name(&name) {
            Ok(Self(name))
        } else {
            Err(Failure::AnotherForm)
        }
    }
}

impl NameInTheRecord {
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}

impl NameOfAWork {
    pub fn of(word: &str) -> Result<Self, Failure> {
        if let Some(id) = Identifier::of(word) {
            Err(Failure::AnIdentifier(id))
        } else if is_written_as_a_name(word) {
            Ok(Self(word.to_owned()))
        } else {
            Err(Failure::AnotherForm)
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}
