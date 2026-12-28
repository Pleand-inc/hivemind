use std::fmt;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use crate::agent;
use crate::hold::{Hold, Moment};
use crate::identifier::Identifier;
use crate::key;
use crate::own_folder::{self, OwnFolder};
use crate::record::{self, Record, State};
use crate::requests::{self, Reason, Server, Work};
use crate::settings::{self, Agent};
use crate::steps::Steps;
use crate::waiting_steps;

const LOCK: &str = "lock";

#[derive(Debug)]
pub enum NoSession {
    HoldTooShort,
    Agent(agent::Failure),
}

#[derive(Debug)]
pub enum UntakenStep {
    Waits(Identifier, waiting_steps::Failure),
    WorkOfAnotherComputer(Identifier),
}

#[derive(Debug)]
pub enum Notice {
    NoWork,
    Untaken(UntakenStep),
}

#[derive(Debug)]
pub enum Failure {
    Settings(settings::Failure),
    TakingIsOff(PathBuf),
    FolderNotRead(PathBuf, io::Error),
    NoFolder(PathBuf),
    Key(key::Failure),
    NotLocked(own_folder::Failure),
    AnotherRunIsAtWork,
    AStepIsBeingTold,
    Record(record::Failure),
    NoWorkRead(requests::Failure),
    NoSession(Identifier, NoSession),
    StartedBefore(Identifier),
    Untaken(UntakenStep),
}

pub struct Run {
    pub started: Option<Identifier>,
    pub notices: Vec<Notice>,
    pub end: Result<(), Failure>,
}

struct Taking {
    own: OwnFolder,
    folder: PathBuf,
    agent: Agent,
    server: Server,
    started: Option<Identifier>,
    notices: Vec<Notice>,
    _held_until_the_end: [File; 2],
}

impl NoSession {
    const fn reason(&self) -> Reason {
        match self {
            Self::HoldTooShort => Reason::HoldTooShort,
            Self::Agent(cause) => cause.reason(),
        }
    }
}

impl fmt::Display for NoSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HoldTooShort => {
                formatter.write_str("Too little of the hold on the work was left for a start.")
            }
            Self::Agent(cause) => cause.fmt(formatter),
        }
    }
}

impl fmt::Display for UntakenStep {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Waits(id, cause) => write!(
                formatter,
                "A step of the work {} waits, and the next run tells it. {cause}",
                id.text()
            ),
            Self::WorkOfAnotherComputer(id) => write!(
                formatter,
                "The server does not count {} as a work of this computer.",
                id.text()
            ),
        }
    }
}

impl fmt::Display for Notice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWork => formatter.write_str("The server has no work for this computer."),
            Self::Untaken(step) => step.fmt(formatter),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Settings(cause) => cause.fmt(formatter),
            Self::TakingIsOff(file) => write!(
                formatter,
                "This computer takes no work until \"take\" is true in {}.",
                file.display()
            ),
            Self::FolderNotRead(folder, cause) => write!(
                formatter,
                "The folder for sessions {} could not be read: {cause}",
                folder.display()
            ),
            Self::NoFolder(folder) => write!(
                formatter,
                "The folder for sessions {} is no folder.",
                folder.display()
            ),
            Self::Key(cause) => cause.fmt(formatter),
            Self::NotLocked(cause) => cause.fmt(formatter),
            Self::AnotherRunIsAtWork => {
                formatter.write_str("Another run of hivemind work take is at work.")
            }
            Self::AStepIsBeingTold => formatter
                .write_str("The step of a session is being told, and this run asked for no work."),
            Self::Record(cause) => cause.fmt(formatter),
            Self::NoWorkRead(cause) => cause.fmt(formatter),
            Self::NoSession(id, cause) => write!(
                formatter,
                "The start of a session for the work {} is told as {}. {cause}",
                id.text(),
                cause.reason().word()
            ),
            Self::StartedBefore(id) => write!(
                formatter,
                "The work {} was started before on this computer, and it is started once.",
                id.text()
            ),
            Self::Untaken(step) => step.fmt(formatter),
        }
    }
}

fn look_at_the_folder(folder: &Path) -> Result<(), Failure> {
    let found =
        fs::metadata(folder).map_err(|cause| Failure::FolderNotRead(folder.to_owned(), cause))?;
    if found.is_dir() {
        Ok(())
    } else {
        Err(Failure::NoFolder(folder.to_owned()))
    }
}

fn taking_on_this_computer(own: OwnFolder) -> Result<Taking, Failure> {
    let settings = settings::of_this_computer(&own).map_err(Failure::Settings)?;
    if !settings.take {
        return Err(Failure::TakingIsOff(settings::file_of(&own)));
    }
    look_at_the_folder(&settings.folder)?;
    let key = key::of_this_computer(&own).map_err(Failure::Key)?;
    let lock = own
        .lock_unless_held(LOCK)
        .map_err(Failure::NotLocked)?
        .ok_or(Failure::AnotherRunIsAtWork)?;
    let turn = waiting_steps::turn(&own)
        .map_err(Failure::NotLocked)?
        .ok_or(Failure::AStepIsBeingTold)?;
    Ok(Taking {
        own,
        folder: settings.folder,
        agent: settings.agent,
        server: Server::at(settings.server, key),
        started: None,
        notices: Vec::new(),
        _held_until_the_end: [lock, turn],
    })
}

impl Taking {
    fn keep(&self, record: &Record) -> Result<(), Failure> {
        record.write(&self.own).map_err(Failure::Record)
    }

    fn untaken_after_telling(&self, record: &mut Record) -> Vec<UntakenStep> {
        let telling = waiting_steps::tell(&self.server, &self.own, record);
        let given_up = (!telling.given_up.is_empty())
            .then(|| UntakenStep::WorkOfAnotherComputer(record.id.clone()));
        let waits = telling
            .end
            .err()
            .map(|cause| UntakenStep::Waits(record.id.clone(), cause));
        given_up.into_iter().chain(waits).collect()
    }

    fn notice(&mut self, untaken: Vec<UntakenStep>) {
        self.notices
            .extend(untaken.into_iter().map(Notice::Untaken));
    }

    fn tell_what_waits(&mut self, mut record: Record) -> Result<(), Failure> {
        for step in self.untaken_after_telling(&mut record) {
            match step {
                UntakenStep::Waits(..) => return Err(Failure::Untaken(step)),
                UntakenStep::WorkOfAnotherComputer(_) => self.notices.push(Notice::Untaken(step)),
            }
        }
        Ok(())
    }

    fn start_a_session(&self, id: &Identifier, hold: &Hold) -> Result<(), NoSession> {
        if hold.has_time_for_a_start_at(&Moment::now()) {
            agent::start(&self.agent, &self.folder, id).map_err(NoSession::Agent)
        } else {
            Err(NoSession::HoldTooShort)
        }
    }

    fn start(&mut self, work: Work, asked: Moment) -> Result<(), Failure> {
        let mut record = Record {
            id: work.id,
            asks: work.asks,
            state: State::Starting,
            told: false,
            steps: Steps::default(),
        };
        self.keep(&record)?;
        let hold = Hold {
            seconds: work.held_for_seconds,
            asked,
        };
        let start = self.start_a_session(&record.id, &hold);
        self.started = start.is_ok().then(|| record.id.clone());
        record.state = start
            .as_ref()
            .map_or_else(|cause| State::Failed(cause.reason()), |()| State::Started);
        self.keep(&record)?;
        let mut untaken = self.untaken_after_telling(&mut record);
        match start {
            Ok(()) => untaken
                .pop()
                .map_or(Ok(()), |step| Err(Failure::Untaken(step))),
            Err(cause) => {
                self.notice(untaken);
                Err(Failure::NoSession(record.id, cause))
            }
        }
    }

    fn tell_once_more(&mut self, record: Record) -> Result<(), Failure> {
        let mut record = record.with_each_step_waiting();
        self.keep(&record)?;
        let untaken = self.untaken_after_telling(&mut record);
        self.notice(untaken);
        Err(Failure::StartedBefore(record.id))
    }

    fn take_one_work(&mut self) -> Result<(), Failure> {
        for record in record::all(&self.own).map_err(Failure::Record)? {
            self.tell_what_waits(record)?;
        }
        let asked = Moment::now();
        let Some(work) = self.server.next_work().map_err(Failure::NoWorkRead)? else {
            self.notices.push(Notice::NoWork);
            return Ok(());
        };
        match record::of_the_work(&self.own, work.id.clone()).map_err(Failure::Record)? {
            Some(record) => self.tell_once_more(record),
            None => self.start(work, asked),
        }
    }
}

#[must_use]
pub fn run(own: OwnFolder) -> Run {
    match taking_on_this_computer(own) {
        Ok(mut taking) => {
            let end = taking.take_one_work();
            Run {
                started: taking.started,
                notices: taking.notices,
                end,
            }
        }
        Err(cause) => Run {
            started: None,
            notices: Vec::new(),
            end: Err(cause),
        },
    }
}
