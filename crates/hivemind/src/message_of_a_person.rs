use std::mem;

use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::field::Field;

const TYPED: &str = "user";
const ATTACHED: &str = "attachment";
const SENT_WHILE_THE_SESSION_WORKED: &str = "queued_command";
const PERSON: &str = "human";
const IN_THE_BACKGROUND: &str = "bg";
const TEXT: &str = "text";

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Origin {
    kind: String,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Part {
    #[serde(rename = "type")]
    kind: String,
    text: String,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Content {
    Text(String),
    Parts(Vec<Field<Part>>),
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Message {
    #[serde(default)]
    content: Field<Content>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Attachment {
    #[serde(rename = "type")]
    kind: String,
    origin: Origin,
    #[serde(default)]
    prompt: Field<Content>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    origin: Field<Origin>,
    #[serde(default)]
    message: Field<Message>,
    #[serde(default)]
    attachment: Field<Attachment>,
    #[serde(default, rename = "sessionKind")]
    kind_of_the_session: Field<String>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

struct MessageOfAPerson {
    texts: Vec<String>,
    is_in_the_background: bool,
}

#[derive(Default)]
pub struct MessagesOfAPerson {
    has_read_the_first: bool,
}

impl Origin {
    fn is_a_person(&self) -> bool {
        self.kind == PERSON
    }
}

impl Content {
    fn texts(self) -> Vec<String> {
        match self {
            Self::Text(text) => vec![text],
            Self::Parts(parts) => parts
                .into_iter()
                .filter_map(Field::read)
                .filter(|part| part.kind == TEXT)
                .map(|part| part.text)
                .collect(),
        }
    }
}

impl Line {
    fn is_in_the_background(&self) -> bool {
        matches!(&self.kind_of_the_session, Field::OfItsForm(kind) if kind == IN_THE_BACKGROUND)
    }

    fn content_that_a_person_typed(self) -> Option<Field<Content>> {
        self.origin.read().filter(Origin::is_a_person)?;
        Some(
            self.message
                .read()
                .map_or(Field::Missing, |message| message.content),
        )
    }

    fn content_that_a_person_sent_while_the_session_worked(self) -> Option<Field<Content>> {
        self.attachment
            .read()
            .filter(|attachment| {
                attachment.kind == SENT_WHILE_THE_SESSION_WORKED && attachment.origin.is_a_person()
            })
            .map(|attachment| attachment.prompt)
    }

    fn content_of_a_person(self) -> Option<Field<Content>> {
        match self.kind.as_str() {
            TYPED => self.content_that_a_person_typed(),
            ATTACHED => self.content_that_a_person_sent_while_the_session_worked(),
            _ => None,
        }
    }
}

fn can_be_of_a_person(line: &[u8]) -> bool {
    line.windows(PERSON.len())
        .any(|word| word == PERSON.as_bytes())
}

impl MessageOfAPerson {
    fn in_the_line(line: &[u8]) -> Option<Self> {
        if !can_be_of_a_person(line) {
            return None;
        }
        let Ok(line) = serde_json::from_slice::<Line>(line) else {
            return None;
        };
        let is_in_the_background = line.is_in_the_background();
        line.content_of_a_person().map(|content| Self {
            texts: content.read().map_or_else(Vec::new, Content::texts),
            is_in_the_background,
        })
    }
}

impl MessagesOfAPerson {
    pub fn texts_that_count_in(&mut self, line: &[u8]) -> Vec<String> {
        let Some(message) = MessageOfAPerson::in_the_line(line) else {
            return Vec::new();
        };
        let is_the_first = !mem::replace(&mut self.has_read_the_first, true);
        let started_the_session = is_the_first && message.is_in_the_background;
        if started_the_session {
            Vec::new()
        } else {
            message.texts
        }
    }
}
