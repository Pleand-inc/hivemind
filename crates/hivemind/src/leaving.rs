use std::ffi::OsString;
use std::fmt::{self, Display};
use std::io::ErrorKind;
use std::time::Instant;

use crate::cleared_sessions;
use crate::hook::{self, Opened};
use crate::identifier::Identifier;
use crate::key::{self, Key};
use crate::one_line::as_a_sentence;
use crate::own_folder::OwnFolder;
use crate::process::Process;
use crate::reminder::names_in_a_sentence;
use crate::requests::{self, LONGEST_WAIT_OF_A_HOOK, Server};
use crate::session_of_a_command::{self, session_that_runs_it};
use crate::settings::{self, Settings};

const WHAT_THE_PERSON_CAN_DO: &str = "A work that this session holds can stay held. To go on with it, resume this session, or ask another one to take it over by the name of the work.";
const WHAT_THE_PERSON_CAN_DO_FOR_AN_EARLIER_ONE: &str = "A work that such a session holds can stay held. To go on with it, resume that session, or ask another one to take it over by the name of the work.";

#[derive(Debug)]
pub struct NotTaken {
    this_session: bool,
    earlier: Vec<Identifier>,
    first_cause: requests::Failure,
}

#[derive(Debug)]
pub enum Failure {
    PersonNotKnown(hook::Failure),
    SessionNotKnown(session_of_a_command::Failure),
    Settings(settings::Failure),
    Key(key::Failure),
    NotKnownWhetherEachWasTaken(NotTaken),
}

#[must_use]
pub fn line_when_nothing_was_sent(cause: &impl Display) -> String {
    format!(
        "The works of this session were not let go of. {} {WHAT_THE_PERSON_CAN_DO}",
        as_a_sentence(cause)
    )
}

impl Display for NotTaken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let earlier = names_in_a_sentence(&self.earlier.iter().collect::<Vec<_>>());
        let (sessions, what_the_person_can_do) = match (self.this_session, self.earlier.is_empty())
        {
            (_, true) => ("this session".to_owned(), WHAT_THE_PERSON_CAN_DO),
            (true, false) => (
                format!("this session and of {earlier}, before `/clear`,"),
                WHAT_THE_PERSON_CAN_DO_FOR_AN_EARLIER_ONE,
            ),
            (false, false) => (
                format!("{earlier}, before `/clear`,"),
                WHAT_THE_PERSON_CAN_DO_FOR_AN_EARLIER_ONE,
            ),
        };
        write!(
            formatter,
            "It is not known whether the works of {sessions} were let go of. {} {what_the_person_can_do}",
            as_a_sentence(&self.first_cause)
        )
    }
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let line = match self {
            Self::PersonNotKnown(cause) => line_when_nothing_was_sent(cause),
            Self::SessionNotKnown(cause) => line_when_nothing_was_sent(cause),
            Self::Settings(cause) => line_when_nothing_was_sent(cause),
            Self::Key(cause) => line_when_nothing_was_sent(cause),
            Self::NotKnownWhetherEachWasTaken(not_taken) => not_taken.to_string(),
        };
        formatter.write_str(&line)
    }
}

#[must_use]
pub const fn nobody_was_there(opened: &Result<Opened, hook::Failure>) -> bool {
    matches!(opened, Ok(Opened::ByNoPerson | Opened::InTheCloud))
}

#[must_use]
pub fn is_not_set_up(
    settings: &Result<Settings, settings::Failure>,
    key: &Result<Key, key::Failure>,
) -> bool {
    let has_no_settings = matches!(
        settings,
        Err(settings::Failure::NotRead(_, cause)) if cause.kind() == ErrorKind::NotFound
    );
    has_no_settings || matches!(key, Err(key::Failure::NotSet(_)))
}

fn sessions_that_stayed_behind(
    left: &Identifier,
    process: &Process,
    own: &OwnFolder,
) -> Vec<Identifier> {
    cleared_sessions::that_a_following_names(left, process, own)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .map(|note| note.session)
        .collect()
}

fn tell_each_leaving(
    left: &Identifier,
    earlier: Vec<Identifier>,
    server: &mut Server,
) -> Result<(), NotTaken> {
    let began = Instant::now();
    let mut leaving_of = |session: &Identifier| {
        let time_left = LONGEST_WAIT_OF_A_HOOK.saturating_sub(began.elapsed());
        server.tell_the_leaving_of(session, time_left)
    };
    let mut first_cause = leaving_of(left).err();
    let this_session = first_cause.is_some();
    let mut not_taken = Vec::new();
    for session in earlier {
        if let Err(cause) = leaving_of(&session) {
            first_cause = first_cause.or(Some(cause));
            not_taken.push(session);
        }
    }
    first_cause.map_or(Ok(()), |first_cause| {
        Err(NotTaken {
            this_session,
            earlier: not_taken,
            first_cause,
        })
    })
}

fn server_of(
    settings: Result<Settings, settings::Failure>,
    key: Result<Key, key::Failure>,
) -> Result<Server, Failure> {
    let address = settings.map_err(Failure::Settings)?.server;
    Ok(Server::at(address, key.map_err(Failure::Key)?))
}

pub fn tell_that_it_was_archived(
    archived: &Identifier,
    process: &Process,
    own: &OwnFolder,
) -> Result<(), Failure> {
    let mut server = server_of(settings::of_this_computer(own), key::of_this_computer(own))?;
    let earlier = sessions_that_stayed_behind(archived, process, own);
    tell_each_leaving(archived, earlier, &mut server).map_err(Failure::NotKnownWhetherEachWasTaken)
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
    if is_not_set_up(&settings, &key) || is_of_a_work {
        return Ok(());
    }
    let Opened::ByAPerson(process) = opened.map_err(Failure::PersonNotKnown)? else {
        return Ok(());
    };
    let left = session.map_err(Failure::SessionNotKnown)?.of_claude_code;
    let mut server = server_of(settings, key)?;
    let earlier = sessions_that_stayed_behind(&left, &process, own);
    tell_each_leaving(&left, earlier, &mut server).map_err(Failure::NotKnownWhetherEachWasTaken)
}
