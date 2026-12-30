use hivemind_rules::is_time_for_a_round;

use crate::accompanied_session::AccompaniedSession;
use crate::identifier::Identifier;
use crate::key;
use crate::last_sign::{LastSign, Met};
use crate::list_of_sessions::SessionInAProcess;
use crate::moment::{Moment, millisecond_of};
use crate::own_folder::OwnFolder;
use crate::process::Process;
use crate::record::{self, AllRecords};
use crate::requests::{Server, Sign, StateOfASession};
use crate::session_of_a_command::is_of_the_session;
use crate::settings::{self, SignsOfSessions};
use crate::shared_reading::SharedReading;

const MILLISECONDS_AFTER_ONE_THAT_WAS_TAKEN: u64 = 300_000;
const MILLISECONDS_AFTER_ONE_THAT_WAS_NOT_TAKEN: u64 = 60_000;
const THE_FIRST_THAT_ONE_WINDOW_HAS: [StateOfASession; 3] = [
    StateOfASession::Working,
    StateOfASession::Asking,
    StateOfASession::Idle,
];

#[derive(PartialEq, Eq)]
struct Told {
    session: Identifier,
    state: Option<StateOfASession>,
}

struct Last {
    millisecond: u64,
    was_taken: bool,
}

struct WayToTheServer {
    server: Server,
    list: SharedReading,
}

struct Seen {
    process: u32,
    records: AllRecords,
    listed: Vec<SessionInAProcess>,
}

impl WayToTheServer {
    fn send(&mut self, session: &Identifier, sign: Sign) -> Met {
        self.server
            .tell_how_a_session_is(session, sign)
            .map_or_else(Met::NotTaken, |()| Met::Taken)
    }
}

impl Seen {
    fn in_the_window(&self) -> Option<Told> {
        self.listed
            .iter()
            .find(|listed| listed.process == self.process)
            .map(|listed| Told {
                session: listed.session.clone(),
                state: self.state_of(&listed.session),
            })
    }

    fn state_of(&self, session: &Identifier) -> Option<StateOfASession> {
        let states: Vec<_> = self
            .listed
            .iter()
            .filter(|listed| listed.session == *session)
            .filter_map(|listed| listed.state)
            .collect();
        THE_FIRST_THAT_ONE_WINDOW_HAS
            .into_iter()
            .find(|state| states.contains(state))
    }

    fn is_of_a_work(&self, session: &Identifier) -> bool {
        self.records
            .read
            .iter()
            .any(|record| is_of_the_session(record, session))
    }

    fn goes_on_elsewhere(&self, session: &Identifier) -> bool {
        self.listed
            .iter()
            .filter(|listed| listed.session == *session && listed.process != self.process)
            .any(|listed| Process::with_the_number(listed.process).is_some())
    }

    fn is_gone(&self, session: &Identifier) -> bool {
        !self.is_of_a_work(session) && !self.goes_on_elsewhere(session)
    }
}

pub struct Signs {
    own: OwnFolder,
    told: Option<Told>,
    last: Option<Last>,
}

impl Signs {
    #[must_use]
    pub const fn before_the_first(own: OwnFolder) -> Self {
        Self {
            own,
            told: None,
            last: None,
        }
    }

    fn way_to_the_server(&self) -> Result<Option<WayToTheServer>, Met> {
        let settings = settings::of_this_computer(&self.own).map_err(Met::NoSettings)?;
        if matches!(settings.signs, SignsOfSessions::AreOff) {
            return Ok(None);
        }
        let key = key::of_this_computer(&self.own).map_err(Met::NoKey)?;
        Ok(Some(WayToTheServer {
            server: Server::at(settings.server, key),
            list: SharedReading::of(settings.sessions, self.own.clone()),
        }))
    }

    fn records_unless_they_name(&self, process: &Process) -> Option<AllRecords> {
        let records = record::all(&self.own).unwrap_or_default();
        (!records.name_as_a_session(process)).then_some(records)
    }

    fn keep(&self, met: &Met, now: &impl Fn() -> Moment) {
        LastSign::that_met(met, now().by_the_day).keep(&self.own);
    }

    fn is_due(&self, in_the_window: &Told, now: Moment) -> bool {
        self.last.as_ref().is_none_or(|last| {
            let went_by = |pause| {
                is_time_for_a_round(last.millisecond, pause, millisecond_of(now.by_the_day))
            };
            if last.was_taken {
                self.told.as_ref() != Some(in_the_window)
                    || went_by(MILLISECONDS_AFTER_ONE_THAT_WAS_TAKEN)
            } else {
                went_by(MILLISECONDS_AFTER_ONE_THAT_WAS_NOT_TAKEN)
            }
        })
    }

    fn tell_how_it_is(
        &mut self,
        session: &AccompaniedSession,
        now: &impl Fn() -> Moment,
    ) -> Result<(), Met> {
        let Some(records) = self.records_unless_they_name(&session.process) else {
            return Ok(());
        };
        let Some(mut way) = self.way_to_the_server()? else {
            self.last = None;
            return Ok(());
        };
        let process = session.process.number;
        let seen = Seen {
            listed: way
                .list
                .for_the_process(process, now().by_the_day)
                .map_err(Met::NoList)?,
            process,
            records,
        };
        let in_the_window = seen.in_the_window().ok_or(Met::NotInTheList)?;
        let before = self
            .told
            .take_if(|told| told.session != in_the_window.session);
        if let Some(before) = before
            && seen.is_gone(&before.session)
            && session.goes_on()
        {
            self.keep(&way.send(&before.session, Sign::Gone), now);
        }
        if seen.is_of_a_work(&in_the_window.session)
            || !self.is_due(&in_the_window, now())
            || !session.goes_on()
        {
            return Ok(());
        }
        let met = way.send(&in_the_window.session, Sign::Lives(in_the_window.state));
        self.keep(&met, now);
        self.told = Some(in_the_window);
        self.last = Some(Last {
            millisecond: millisecond_of(now().by_the_day),
            was_taken: matches!(met, Met::Taken),
        });
        Ok(())
    }

    fn tell_that_it_is_gone(
        &mut self,
        session: &AccompaniedSession,
        now: &impl Fn() -> Moment,
    ) -> Result<(), Met> {
        let Some(told) = self.told.take() else {
            return Ok(());
        };
        let Some(records) = self.records_unless_they_name(&session.process) else {
            return Ok(());
        };
        let Some(mut way) = self.way_to_the_server()? else {
            return Ok(());
        };
        let seen = Seen {
            listed: way
                .list
                .read_anew_at(now().by_the_day)
                .map_err(Met::NoList)?,
            process: session.process.number,
            records,
        };
        if seen.is_gone(&told.session) && session.has_ended() {
            self.keep(&way.send(&told.session, Sign::Gone), now);
        }
        Ok(())
    }

    pub fn look(&mut self, session: &AccompaniedSession, now: &impl Fn() -> Moment) {
        if let Err(met) = self.tell_how_it_is(session, now) {
            self.keep(&met, now);
        }
    }

    pub fn tell_the_end(&mut self, session: &AccompaniedSession, now: &impl Fn() -> Moment) {
        if let Err(met) = self.tell_that_it_is_gone(session, now) {
            self.keep(&met, now);
        }
    }
}
