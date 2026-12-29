use indexmap::IndexMap;
use serde::Serialize;
use serde_json::value::{RawValue, to_raw_value};

pub type Object = IndexMap<String, Json>;

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Json {
    Object(Object),
    List(Vec<Self>),
    AsItWasWritten(Box<RawValue>),
}

fn opened(written: Box<RawValue>) -> Result<Json, serde_json::Error> {
    match written.get().as_bytes().first() {
        Some(b'{') => serde_json::from_str::<IndexMap<String, Box<RawValue>>>(written.get())?
            .into_iter()
            .map(|(key, value)| Ok((key, opened(value)?)))
            .collect::<Result<_, _>>()
            .map(Json::Object),
        Some(b'[') => serde_json::from_str::<Vec<Box<RawValue>>>(written.get())?
            .into_iter()
            .map(opened)
            .collect::<Result<_, _>>()
            .map(Json::List),
        Some(_) | None => Ok(Json::AsItWasWritten(written)),
    }
}

impl Json {
    pub fn in_the_text(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        opened(serde_json::from_slice(bytes)?)
    }

    pub fn of(value: &impl Serialize) -> Result<Self, serde_json::Error> {
        opened(to_raw_value(value)?)
    }

    #[must_use]
    pub const fn as_object(&self) -> Option<&Object> {
        match self {
            Self::Object(object) => Some(object),
            Self::List(_) | Self::AsItWasWritten(_) => None,
        }
    }

    pub const fn as_object_to_change(&mut self) -> Option<&mut Object> {
        match self {
            Self::Object(object) => Some(object),
            Self::List(_) | Self::AsItWasWritten(_) => None,
        }
    }

    #[must_use]
    pub fn as_list(&self) -> Option<&[Self]> {
        match self {
            Self::List(list) => Some(list),
            Self::Object(_) | Self::AsItWasWritten(_) => None,
        }
    }

    pub const fn as_list_to_change(&mut self) -> Option<&mut Vec<Self>> {
        match self {
            Self::List(list) => Some(list),
            Self::Object(_) | Self::AsItWasWritten(_) => None,
        }
    }

    #[must_use]
    pub fn as_text(&self) -> Option<String> {
        match self {
            Self::AsItWasWritten(written) => {
                serde_json::from_str::<Option<String>>(written.get()).unwrap_or_default()
            }
            Self::Object(_) | Self::List(_) => None,
        }
    }
}
