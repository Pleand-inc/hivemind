use std::ffi::OsStr;
use std::time::{Duration, Instant};

use crate::identifier::Identifier;
use crate::list_of_sessions::{Session, listed_by};
use crate::own_folder::OwnFolder;
use crate::process::Process;
use crate::record::{self, Record};
use crate::requests::SessionStep;
use crate::settings::{self, Program};
use crate::steps::Keeping;
use crate::tell::server_of_this_computer;
use crate::waiting_steps::{self, Told, tell_the_first, turn_that_is_free};

const LONGEST_LIST: Duration = Duration::from_secs(10);

pub struct WatchedWork {
    own: OwnFolder,
    id: Identifier,
    session: Session,
    session_is_written: bool,
    program_of_the_list: Option<Program>,
    passed_its_steps_over: bool,
}

impl WatchedWork {
    #[must_use]
    pub const fn with_the_session(session: Session, id: Identifier, own: OwnFolder) -> Self {
        Self {
            own,
            id,
            session,
            session_is_written: true,
            program_of_the_list: None,
            passed_its_steps_over: false,
        }
    }

    fn record(&self) -> Result<Record, record::Failure> {
        record::called(&self.own, OsStr::new(self.id.text()))
    }

    pub fn remember_the_program_of_the_list(&mut self) {
        if let Ok(settings) = settings::of_this_computer(&self.own) {
            self.program_of_the_list = Some(settings.sessions);
        }
    }

    pub fn process_that_replaced_the_last(&mut self) -> Option<Process> {
        let program = self.program_of_the_list.as_ref()?;
        let Ok(sessions) = listed_by(program, Instant::now() + LONGEST_LIST) else {
            return None;
        };
        self.session = sessions
            .into_iter()
            .find(|session| session.id == self.session.id)?;
        self.session_is_written = false;
        Some(self.session.process.clone())
    }

    pub fn write_the_session_down(&mut self) {
        if self.session_is_written {
            return;
        }
        let Ok(Some(_held_until_the_end)) = turn_that_is_free(&self.own) else {
            return;
        };
        let Ok(mut record) = self.record() else {
            return;
        };
        record.session = Some(self.session.clone());
        self.session_is_written = record.write(&self.own).is_ok();
    }

    #[must_use]
    pub fn has_to_tell(&self) -> bool {
        self.record().map_or(true, |record| {
            record.first_step_that_waits().is_some() || !record.steps.hold_an_end_of_the_session()
        })
    }

    fn tell_what_waits(&self, mut record: Record) -> Record {
        loop {
            let Ok(mut server) = server_of_this_computer(&self.own) else {
                return record;
            };
            match tell_the_first(&mut server, &self.own, &mut record) {
                Ok(Told::Taken | Told::GivenUp(_)) => {}
                Ok(Told::Nothing) | Err(waiting_steps::Failure::NotTaken(_)) => return record,
                Err(waiting_steps::Failure::AnswerNotKept(_)) => {
                    return record.with_the_first_step_that_waits_told();
                }
            }
        }
    }

    fn record_after_telling_what_waits(&mut self) -> Result<Record, record::Failure> {
        self.passed_its_steps_over = false;
        let record = self.record()?;
        if record.first_step_that_waits().is_none() {
            return Ok(record);
        }
        let Ok(Some(_held_until_the_end)) = turn_that_is_free(&self.own) else {
            self.passed_its_steps_over = true;
            return Ok(record);
        };
        self.record().map(|record| self.tell_what_waits(record))
    }

    pub fn tell_what_it_passed_over(&mut self) {
        if self.passed_its_steps_over {
            match self.record_after_telling_what_waits() {
                Ok(_) | Err(_) => {}
            }
        }
    }

    pub fn send_a_heartbeat(&mut self) {
        if !self
            .record_after_telling_what_waits()
            .is_ok_and(|record| record.told)
        {
            return;
        }
        if let Ok(mut server) = server_of_this_computer(&self.own) {
            match server.send_a_heartbeat_of(&self.id) {
                Ok(()) | Err(_) => {}
            }
        }
    }

    pub fn tell_the_end(&mut self) {
        let Ok(Some(_held_until_the_end)) = waiting_steps::turn(&self.own) else {
            return;
        };
        self.passed_its_steps_over = false;
        let Ok(mut record) = self.record() else {
            return;
        };
        let is_kept = match record.steps.keep(&SessionStep::SessionEnded) {
            Keeping::New => record.write(&self.own).is_ok(),
            Keeping::Waits | Keeping::ToldBefore | Keeping::EndedBefore(_) => true,
        };
        if is_kept {
            self.tell_what_waits(record);
        }
    }
}
