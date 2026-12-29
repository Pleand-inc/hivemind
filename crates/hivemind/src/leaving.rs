use std::ffi::OsString;
use std::fmt::{self, Display};
use std::io::ErrorKind;

use crate::hook::{self, Opened};
use crate::key::{self, Key};
use crate::one_line::in_one_line;
use crate::own_folder::OwnFolder;
use crate::requests::{self, ReceptionOfALeaving, Server};
use crate::session_of_a_command::{self, session_that_runs_it};
use crate::settings::{self, Settings};

const WHAT_THE_PERSON_CAN_DO: &str = "A work that this session holds can stay held. To go on with it, resume this session, or ask another one to take it over by the name of the work.";

#[derive(Debug)]
pub enum Failure {
    PersonNotKnown(hook::Failure),
    SessionNotKnown(session_of_a_command::Failure),
    Settings(settings::Failure),
    Key(key::Failure),
    NotKnownWhetherItWasTaken(requests::Failure),
}

fn as_a_sentence(cause: &impl Display) -> String {
    let cause = in_one_line(&cause.to_string());
    if cause.ends_with('.') {
        cause
    } else {
        cause + "."
    }
}

#[must_use]
pub fn line_when_nothing_was_sent(cause: &impl Display) -> String {
    format!(
        "The works of this session were not let go of. {} {WHAT_THE_PERSON_CAN_DO}",
        as_a_sentence(cause)
    )
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let line = match self {
            Self::PersonNotKnown(cause) => line_when_nothing_was_sent(cause),
            Self::SessionNotKnown(cause) => line_when_nothing_was_sent(cause),
            Self::Settings(cause) => line_when_nothing_was_sent(cause),
            Self::Key(cause) => line_when_nothing_was_sent(cause),
            Self::NotKnownWhetherItWasTaken(cause) => format!(
                "It is not known whether the works of this session were let go of. {} {WHAT_THE_PERSON_CAN_DO}",
                as_a_sentence(cause)
            ),
        };
        formatter.write_str(&line)
    }
}

#[must_use]
pub const fn nobody_was_there(opened: &Result<Opened, hook::Failure>) -> bool {
    matches!(opened, Ok(Opened::ByNoPerson | Opened::InTheCloud))
}

fn is_not_set_up(
    settings: &Result<Settings, settings::Failure>,
    key: &Result<Key, key::Failure>,
) -> bool {
    let has_no_settings = matches!(
        settings,
        Err(settings::Failure::NotRead(_, cause)) if cause.kind() == ErrorKind::NotFound
    );
    has_no_settings || matches!(key, Err(key::Failure::NotSet(_)))
}

pub fn tell_the_server(
    own: &OwnFolder,
    opened: Result<Opened, hook::Failure>,
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<(), Failure> {
    let settings = settings::of_this_computer(own);
    let key = key::of_this_computer(own);
    let session = session_that_runs_it(own, variable);
    let is_of_a_work = session.as_ref().is_ok_and(|session| session.work.is_some());
    if nobody_was_there(&opened) || is_not_set_up(&settings, &key) || is_of_a_work {
        return Ok(());
    }
    opened.map_err(Failure::PersonNotKnown)?;
    let session = session.map_err(Failure::SessionNotKnown)?;
    let address = settings.map_err(Failure::Settings)?.server;
    let mut server = Server::at(address, key.map_err(Failure::Key)?);
    match server.tell_the_leaving_of(&session.of_claude_code) {
        Ok(ReceptionOfALeaving::Taken | ReceptionOfALeaving::NoLeavingsKnown) => Ok(()),
        Err(cause) => Err(Failure::NotKnownWhetherItWasTaken(cause)),
    }
}
