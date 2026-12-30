use std::fs;
use std::time::{Instant, SystemTime};

use serde::{Deserialize, Serialize};

use crate::list_of_sessions::{
    self, LONGEST_LIST, SessionInAProcess, sessions_in_processes_listed_by,
};
use crate::moment::millisecond_of;
use crate::own_folder::OwnFolder;
use crate::settings::Program;

const FILE: &str = "listed.json";
const MILLISECONDS_FOR_WHICH_IT_IS_USED: u64 = 5_000;

#[derive(Deserialize, Serialize)]
struct Reading {
    at: u64,
    sessions: Vec<SessionInAProcess>,
}

impl Reading {
    fn is_young_at(&self, now: SystemTime) -> bool {
        millisecond_of(now)
            .checked_sub(self.at)
            .is_some_and(|age| age <= MILLISECONDS_FOR_WHICH_IT_IS_USED)
    }

    fn names(&self, process: u32) -> bool {
        self.sessions
            .iter()
            .any(|session| session.process == process)
    }
}

pub struct SharedReading {
    own: OwnFolder,
    program: Program,
}

impl SharedReading {
    #[must_use]
    pub const fn of(program: Program, own: OwnFolder) -> Self {
        Self { own, program }
    }

    fn kept(&self) -> Option<Reading> {
        let bytes = fs::read(self.own.file(FILE)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    fn keep(&self, reading: &Reading) {
        if let Ok(bytes) = serde_json::to_vec(reading) {
            match self.own.write(FILE, &bytes) {
                Ok(()) | Err(_) => {}
            }
        }
    }

    pub fn read_anew_at(
        &self,
        now: SystemTime,
    ) -> Result<Vec<SessionInAProcess>, list_of_sessions::Failure> {
        let reading = Reading {
            at: millisecond_of(now),
            sessions: sessions_in_processes_listed_by(
                &self.program,
                Instant::now() + LONGEST_LIST,
            )?,
        };
        self.keep(&reading);
        Ok(reading.sessions)
    }

    pub fn for_the_process(
        &self,
        number: u32,
        now: SystemTime,
    ) -> Result<Vec<SessionInAProcess>, list_of_sessions::Failure> {
        self.kept()
            .filter(|reading| reading.is_young_at(now) && reading.names(number))
            .map_or_else(|| self.read_anew_at(now), |reading| Ok(reading.sessions))
    }
}
