use std::fmt;
use std::fs;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::key;
use crate::list_of_sessions;
use crate::moment::{millisecond_of, second_in_utc_of};
use crate::own_folder::OwnFolder;
use crate::requests;
use crate::settings;

const FILE: &str = "sign.json";

#[derive(Debug)]
pub enum Met {
    Taken,
    NotTaken(requests::Failure),
    NoSettings(settings::Failure),
    NoKey(key::Failure),
    NoList(list_of_sessions::Failure),
    NotInTheList,
}

impl fmt::Display for Met {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taken => formatter.write_str("The server took the sign."),
            Self::NotTaken(cause) => cause.fmt(formatter),
            Self::NoSettings(cause) => cause.fmt(formatter),
            Self::NoKey(cause) => cause.fmt(formatter),
            Self::NoList(cause) => cause.fmt(formatter),
            Self::NotInTheList => {
                formatter.write_str("The list of the sessions does not name the session.")
            }
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct LastSign {
    #[serde(rename = "at")]
    millisecond: u64,
    met: String,
}

impl LastSign {
    #[must_use]
    pub fn that_met(met: &Met, now: SystemTime) -> Self {
        Self {
            millisecond: millisecond_of(now),
            met: met.to_string(),
        }
    }

    #[must_use]
    pub fn kept_on_this_computer(own: &OwnFolder) -> Option<Self> {
        let bytes = fs::read(own.file(FILE)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    #[must_use]
    pub fn time_in_utc(&self) -> Option<String> {
        second_in_utc_of(self.millisecond)
    }

    #[must_use]
    pub fn met(&self) -> &str {
        &self.met
    }

    pub fn keep(&self, own: &OwnFolder) {
        if let Ok(bytes) = serde_json::to_vec(self) {
            match own.write(FILE, &bytes) {
                Ok(()) | Err(_) => {}
            }
        }
    }
}
