use std::fmt;
use std::fs;
use std::time::SystemTime;

use hivemind_rules::{is_time_for_a_round, pause_after_failures, pause_with_the_server};
use serde::{Deserialize, Serialize};

use crate::moment::{millisecond_of, second_in_utc_of};
use crate::own_folder::{self, OwnFolder};

const FILE: &str = "round.json";
const BEGAN: &str = "The round began, and it did not end yet.";
const MILLISECONDS_OF_A_SECOND: u64 = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    DidNotFail,
    FailedAtTheServer,
    FailedOnTheComputer,
}

#[derive(Debug)]
pub struct Met {
    pub outcome: Outcome,
    pub seconds_named_by_the_server: Option<u64>,
    pub text: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LastRound {
    #[serde(rename = "at")]
    millisecond: u64,
    #[serde(rename = "pause")]
    seconds_of_the_pause: u64,
    #[serde(rename = "failed")]
    failed_in_a_row: u64,
    met: String,
}

fn before_any_round() -> LastRound {
    LastRound {
        millisecond: 0,
        seconds_of_the_pause: pause_after_failures(0),
        failed_in_a_row: 0,
        met: String::new(),
    }
}

impl LastRound {
    #[must_use]
    pub fn kept_on_this_computer(own: &OwnFolder) -> Option<Self> {
        let bytes = fs::read(own.file(FILE)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    #[must_use]
    pub fn on_this_computer(own: &OwnFolder) -> Self {
        Self::kept_on_this_computer(own).unwrap_or_else(before_any_round)
    }

    #[must_use]
    pub fn time_in_utc(&self) -> Option<String> {
        second_in_utc_of(self.millisecond)
    }

    #[must_use]
    pub fn met(&self) -> &str {
        &self.met
    }

    #[must_use]
    pub fn is_over_at(&self, now: SystemTime) -> bool {
        is_time_for_a_round(
            self.millisecond,
            self.seconds_of_the_pause
                .saturating_mul(MILLISECONDS_OF_A_SECOND),
            millisecond_of(now),
        )
    }

    #[must_use]
    pub fn followed_by_one_that_began_at(self, now: SystemTime) -> Self {
        Self {
            millisecond: millisecond_of(now),
            met: BEGAN.to_owned(),
            ..self
        }
    }

    #[must_use]
    pub fn that_ended_at(self, now: SystemTime, met: Met) -> Self {
        let failed_in_a_row = match met.outcome {
            Outcome::DidNotFail => 0,
            Outcome::FailedAtTheServer | Outcome::FailedOnTheComputer => {
                self.failed_in_a_row.saturating_add(1)
            }
        };
        let own = pause_after_failures(failed_in_a_row);
        Self {
            millisecond: millisecond_of(now),
            seconds_of_the_pause: met.seconds_named_by_the_server.map_or(own, |named| {
                pause_with_the_server(own, named, met.outcome == Outcome::FailedOnTheComputer)
            }),
            failed_in_a_row,
            met: met.text,
        }
    }

    pub fn write(&self, own: &OwnFolder) -> Result<(), Failure> {
        let bytes = serde_json::to_vec(self).map_err(Failure::NotPutIntoJson)?;
        own.write(FILE, &bytes).map_err(Failure::NotKept)
    }
}

#[derive(Debug)]
pub enum Failure {
    NotPutIntoJson(serde_json::Error),
    NotKept(own_folder::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotPutIntoJson(cause) => {
                write!(formatter, "The round could not be put into JSON: {cause}")
            }
            Self::NotKept(cause) => cause.fmt(formatter),
        }
    }
}
