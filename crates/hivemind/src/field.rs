use serde::Deserialize;
use serde::de::IgnoredAny;

#[derive(Default, Deserialize)]
#[serde(untagged)]
pub enum Field<T> {
    OfItsForm(T),
    OfAnotherForm(IgnoredAny),
    #[default]
    #[serde(skip)]
    Missing,
}

impl<T> Field<T> {
    pub fn read(self) -> Option<T> {
        match self {
            Self::OfItsForm(value) => Some(value),
            Self::OfAnotherForm(_) | Self::Missing => None,
        }
    }
}
