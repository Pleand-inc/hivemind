use std::fmt;
use std::fs::{self, File};
use std::io;
use std::mem;
use std::path::{Path, PathBuf};

use hivemind_rules::has_room;

use crate::agent::{self, Agent};
use crate::detached;
use crate::hold::Hold;
use crate::identifier::Identifier;
use crate::key;
use crate::list_of_sessions::Session;
use crate::load::Load;
use crate::moment::Moment;
use crate::own_folder::{self, OwnFolder};
use crate::process::Process;
use crate::record::{self, AllRecords, Record, State};
use crate::requests::{self, Reason, Server, Work};
use crate::settings::{self, Program};
use crate::steps::Steps;
use crate::waiting_steps;
use crate::watcher;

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
pub struct Unwatched {
    id: Identifier,
    cause: detached::Failure,
}

#[derive(Debug)]
pub struct EnoughAtWork {
    works: Vec<Identifier>,
    concurrent: u64,
}

#[derive(Debug)]
pub struct Busy {
    load: Load,
    limit: u32,
}

#[derive(Debug)]
pub enum Notice {
    NoWork,
    EnoughAtWork(EnoughAtWork),
    Busy(Busy),
    Unread(record::Failure),
    Untaken(UntakenStep),
    Unwatched(Unwatched),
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
    Unwatched(Unwatched),
}

pub struct Run {
    pub started: Option<Identifier>,
    pub notices: Vec<Notice>,
    pub end: Result<(), Failure>,
    pub seconds_of_the_pause_named_last: Option<u64>,
}

pub struct LockOfTheRun {
    own: OwnFolder,
    _held_until_the_end: File,
}

struct Ready {
    concurrent: u64,
    load: u32,
    folder: PathBuf,
    agent: Program,
    sessions: Program,
    server: Server,
}

pub struct Taking {
    own: OwnFolder,
    concurrent: u64,
    load: u32,
    agent: Agent,
    sessions: Program,
    server: Server,
    records: AllRecords,
    started: Option<Identifier>,
    unwatched: Vec<Unwatched>,
    notices: Vec<Notice>,
    _turn_held_until_the_end: File,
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
                "A step of the work {} waits, and hivemind tells it later. {cause}",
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

impl fmt::Display for EnoughAtWork {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let works: Vec<_> = self.works.iter().map(Identifier::text).collect();
        write!(
            formatter,
            "No work is asked for, because \"concurrent\" is {} and the sessions of these works are at work: {}.",
            self.concurrent,
            works.join(", ")
        )
    }
}

impl fmt::Display for Busy {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "No work is asked for, because the computer is busy: its load of the last minute is {:.1} for each processor, and \"load\" is {}.",
            self.load.for_each_processor(),
            self.limit
        )
    }
}

impl fmt::Display for Notice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWork => formatter.write_str("The server has no work for this computer."),
            Self::EnoughAtWork(sessions) => sessions.fmt(formatter),
            Self::Busy(computer) => computer.fmt(formatter),
            Self::Unread(cause) => cause.fmt(formatter),
            Self::Untaken(step) => step.fmt(formatter),
            Self::Unwatched(session) => session.fmt(formatter),
        }
    }
}

impl fmt::Display for Unwatched {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Nothing watches the session of the work {}. {}",
            self.id.text(),
            self.cause
        )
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
            Self::Unwatched(session) => session.fmt(formatter),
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

fn ready_on_this_computer(own: &OwnFolder) -> Result<Ready, Failure> {
    let settings = settings::of_this_computer(own).map_err(Failure::Settings)?;
    if !settings.take {
        return Err(Failure::TakingIsOff(settings::file_of(own)));
    }
    look_at_the_folder(&settings.folder)?;
    let key = key::of_this_computer(own).map_err(Failure::Key)?;
    Ok(Ready {
        concurrent: settings.concurrent,
        load: settings.load,
        folder: settings.folder,
        agent: settings.agent,
        sessions: settings.sessions,
        server: Server::at(settings.server, key),
    })
}

impl LockOfTheRun {
    pub fn on_this_computer(own: OwnFolder) -> Result<Self, Failure> {
        let held = own
            .lock_unless_held(LOCK)
            .map_err(Failure::NotLocked)?
            .ok_or(Failure::AnotherRunIsAtWork)?;
        Ok(Self {
            own,
            _held_until_the_end: held,
        })
    }

    #[must_use]
    pub fn finds_a_work_whose_session_is(&self, process: &Process) -> bool {
        record::all(&self.own).is_ok_and(|records| records.name_as_a_session(process))
    }

    fn taking_when(&self, ready: Ready, hivemind: PathBuf) -> Result<Taking, Failure> {
        let turn = waiting_steps::turn(&self.own)
            .map_err(Failure::NotLocked)?
            .ok_or(Failure::AStepIsBeingTold)?;
        Ok(Taking {
            records: record::all(&self.own).map_err(Failure::Record)?,
            own: self.own.clone(),
            concurrent: ready.concurrent,
            load: ready.load,
            agent: Agent {
                program: ready.agent,
                folder: ready.folder,
                hivemind,
            },
            sessions: ready.sessions,
            server: ready.server,
            started: None,
            unwatched: Vec::new(),
            notices: Vec::new(),
            _turn_held_until_the_end: turn,
        })
    }

    pub fn taking(&self, hivemind: PathBuf) -> Result<Taking, Failure> {
        self.taking_when(ready_on_this_computer(&self.own)?, hivemind)
    }
}

impl Run {
    #[must_use]
    pub const fn refused(cause: Failure) -> Self {
        Self {
            started: None,
            notices: Vec::new(),
            end: Err(cause),
            seconds_of_the_pause_named_last: None,
        }
    }
}

impl Taking {
    #[must_use]
    pub fn finds_a_work_whose_session_is(&self, process: &Process) -> bool {
        self.records.name_as_a_session(process)
    }

    fn enough_at_work(&self) -> Option<EnoughAtWork> {
        let works = self.records.works_whose_sessions_are_at_work();
        let at_work = u64::try_from(works.len()).unwrap_or(u64::MAX);
        (!has_room(at_work, self.concurrent)).then_some(EnoughAtWork {
            works,
            concurrent: self.concurrent,
        })
    }

    fn busy_with(&self, load: Load) -> Option<Busy> {
        load.is_as_high_as(self.load).then_some(Busy {
            load,
            limit: self.load,
        })
    }

    fn keep(&self, record: &Record) -> Result<(), Failure> {
        record.write(&self.own).map_err(Failure::Record)
    }

    fn untaken_after_telling(&mut self, record: &mut Record) -> Vec<UntakenStep> {
        let telling = waiting_steps::tell(&mut self.server, &self.own, record);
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

    fn start_a_session(&self, id: &Identifier, hold: &Hold) -> Result<Session, NoSession> {
        if hold.has_time_for_a_start_at(&Moment::now()) {
            self.agent
                .start(id)
                .and_then(|answer| answer.session_in(&self.sessions))
                .map_err(NoSession::Agent)
        } else {
            Err(NoSession::HoldTooShort)
        }
    }

    fn start_the_watcher(&mut self, id: &Identifier) {
        if let Err(cause) = watcher::start(&self.own, id, &self.agent.hivemind) {
            self.unwatched.push(Unwatched {
                id: id.clone(),
                cause,
            });
        }
    }

    fn tell_that_it_started(
        &mut self,
        mut record: Record,
        session: Session,
    ) -> Result<(), Failure> {
        self.started = Some(record.id.clone());
        record.state = State::Started;
        record.session = Some(session);
        self.keep(&record)?;
        self.start_the_watcher(&record.id);
        self.untaken_after_telling(&mut record)
            .pop()
            .map_or(Ok(()), |step| Err(Failure::Untaken(step)))
    }

    fn tell_that_it_failed(&mut self, mut record: Record, cause: NoSession) -> Result<(), Failure> {
        record.state = State::Failed(cause.reason());
        self.keep(&record)?;
        let untaken = self.untaken_after_telling(&mut record);
        self.notice(untaken);
        Err(Failure::NoSession(record.id, cause))
    }

    fn start(&mut self, work: Work, asked: Moment) -> Result<(), Failure> {
        let mut record = Record {
            id: work.id,
            asks: work.asks,
            state: State::Starting,
            told: false,
            session: None,
            ends_at: None,
            steps: Steps::default(),
        };
        self.keep(&record)?;
        let hold = Hold {
            seconds: work.held_for_seconds,
            asked,
        };
        match self.start_a_session(&record.id, &hold) {
            Ok(session) => {
                record.ends_at = work.time.last_millisecond_from(Moment::now().by_the_day);
                self.tell_that_it_started(record, session)
            }
            Err(cause) => self.tell_that_it_failed(record, cause),
        }
    }

    fn tell_once_more(&mut self, record: Record) -> Result<(), Failure> {
        let mut record = record.with_each_step_waiting();
        self.keep(&record)?;
        let untaken = self.untaken_after_telling(&mut record);
        self.notice(untaken);
        Err(Failure::StartedBefore(record.id))
    }

    fn ask_for_one_work(&mut self) -> Result<(), Failure> {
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

    fn take_one_work_unless(&mut self, held_back: Vec<Notice>) -> Result<(), Failure> {
        for work in self.records.works_whose_sessions_are_at_work() {
            self.start_the_watcher(&work);
        }
        let AllRecords { read, mut unread } = mem::take(&mut self.records);
        if let Some(cause) = unread.pop() {
            self.notices.extend(unread.into_iter().map(Notice::Unread));
            return Err(Failure::Record(cause));
        }
        let is_to_ask = held_back.is_empty();
        self.notices.extend(held_back);
        for record in read {
            self.tell_what_waits(record)?;
        }
        if is_to_ask {
            self.ask_for_one_work()
        } else {
            Ok(())
        }
    }

    fn run_unless(mut self, held_back: Vec<Notice>) -> Run {
        let end = self.take_one_work_unless(held_back).and_then(|()| {
            self.unwatched
                .pop()
                .map_or(Ok(()), |last| Err(Failure::Unwatched(last)))
        });
        self.notices
            .extend(self.unwatched.into_iter().map(Notice::Unwatched));
        Run {
            started: self.started,
            notices: self.notices,
            end,
            seconds_of_the_pause_named_last: self.server.seconds_of_the_pause_named_last(),
        }
    }

    #[must_use]
    pub fn run(self) -> Run {
        self.run_unless(Vec::new())
    }

    #[must_use]
    pub fn run_when_there_is_room_beside(self, load: Option<Load>) -> Run {
        let enough = self.enough_at_work().map(Notice::EnoughAtWork);
        let busy = load.and_then(|load| self.busy_with(load)).map(Notice::Busy);
        self.run_unless(enough.into_iter().chain(busy).collect())
    }
}

fn run_under_its_lock(own: OwnFolder, hivemind: PathBuf) -> Result<Run, Failure> {
    let ready = ready_on_this_computer(&own)?;
    let lock = LockOfTheRun::on_this_computer(own)?;
    Ok(lock.taking_when(ready, hivemind)?.run())
}

#[must_use]
pub fn run(own: OwnFolder, hivemind: PathBuf) -> Run {
    run_under_its_lock(own, hivemind).unwrap_or_else(Run::refused)
}
