use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use hivemind_rules::{is_time_for_a_round, pause_after_failures, pause_with_the_server};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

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

fn millisecond_of(moment: SystemTime) -> u64 {
    moment.duration_since(UNIX_EPOCH).map_or(0, |gone| {
        u64::try_from(gone.as_millis()).unwrap_or(u64::MAX)
    })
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
        let second = i64::try_from(self.millisecond / MILLISECONDS_OF_A_SECOND).ok()?;
        OffsetDateTime::from_unix_timestamp(second)
            .ok()?
            .format(&Rfc3339)
            .ok()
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
