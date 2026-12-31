use std::fmt;
use std::fs;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

use crate::check::Check;
use crate::checked_repository::CheckedRepository;
use crate::closed_place::{self, ClosedPlace};
use crate::code_of_a_check::{CheckAtWork, NoCode};
use crate::detached::Detached;
use crate::identifier::Identifier;
use crate::key;
use crate::last_round::{self, LastRound, Met, Outcome};
use crate::line_of_the_checks::{self, EndOfACheck, Reason, Reception, ToldCheck, next_check};
use crate::own_folder::{self, OwnFolder};
use crate::requests::Server;
use crate::settings;
use crate::step_of_a_check::{End, Step};

#[cfg(target_os = "linux")]
use crate::process_on_linux::processes_of_the_place;
#[cfg(target_os = "macos")]
use crate::process_on_macos::processes_of_the_place;

const FOLDER: &str = "checks";
const NAME_OF_THE_LOCK: &str = "run";
const MOST_BYTES_OF_AN_OUTPUT: usize = 1_000_000;
const FIRST_STATUS_AFTER_A_SIGNAL: i32 = 128;
const TRIES_TO_END_WHAT_IS_LEFT: u32 = 100;
const PAUSE_BETWEEN_TRIES: Duration = Duration::from_millis(50);

#[derive(Debug)]
pub enum Notice {
    NoCheck,
    Ended(Identifier, Option<u8>),
    Returned(Identifier, Reason),
}

#[derive(Debug)]
pub enum Failure {
    Settings(settings::Failure),
    NoRepositoryNamed(PathBuf),
    NotLocked(own_folder::Failure),
    AnotherCheckIsAtWork,
    RoundNotKept(last_round::Failure),
    Key(key::Failure),
    FolderNotRead(own_folder::Failure),
    LeftBehind(PathBuf, io::Error),
    NoCheckRead(line_of_the_checks::Failure),
    OfAnotherRepository(Identifier),
    IsOver(Identifier),
    EndNotTaken(Identifier),
}

impl fmt::Display for Notice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCheck => formatter.write_str("The server has no check for this computer."),
            Self::Ended(id, Some(status)) => write!(
                formatter,
                "The check {} ended with the status {status}.",
                id.text()
            ),
            Self::Ended(id, None) => write!(
                formatter,
                "The check {} was ended, because its time was over or its output too large.",
                id.text()
            ),
            Self::Returned(id, reason) => write!(
                formatter,
                "The check {} was not run, and the server was told so: {}.",
                id.text(),
                reason.sentence()
            ),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Settings(cause) => cause.fmt(formatter),
            Self::NoRepositoryNamed(file) => write!(
                formatter,
                "This computer runs no check until \"checks\" names a repository in {}.",
                file.display()
            ),
            Self::NotLocked(cause) | Self::FolderNotRead(cause) => cause.fmt(formatter),
            Self::AnotherCheckIsAtWork => {
                formatter.write_str("Another run of hivemind check take is at work.")
            }
            Self::RoundNotKept(cause) => cause.fmt(formatter),
            Self::Key(cause) => cause.fmt(formatter),
            Self::LeftBehind(folder, cause) => write!(
                formatter,
                "{}, which a check left, could not be deleted: {cause}",
                folder.display()
            ),
            Self::NoCheckRead(cause) => cause.fmt(formatter),
            Self::OfAnotherRepository(id) => write!(
                formatter,
                "The server gave the check {} of a repository that \"checks\" does not name, and it was not run.",
                id.text()
            ),
            Self::IsOver(id) => write!(
                formatter,
                "The server said that the check {} is over, and it was ended.",
                id.text()
            ),
            Self::EndNotTaken(id) => write!(
                formatter,
                "The server did not take the end of the check {}.",
                id.text()
            ),
        }
    }
}

impl Failure {
    const fn outcome(&self) -> Outcome {
        match self {
            Self::NoCheckRead(_) | Self::EndNotTaken(_) => Outcome::FailedAtTheServer,
            Self::LeftBehind(..) | Self::FolderNotRead(_) => Outcome::FailedOnTheComputer,
            Self::Settings(_)
            | Self::NoRepositoryNamed(_)
            | Self::NotLocked(_)
            | Self::AnotherCheckIsAtWork
            | Self::RoundNotKept(_)
            | Self::Key(_)
            | Self::OfAnotherRepository(_)
            | Self::IsOver(_) => Outcome::DidNotFail,
        }
    }
}

impl Notice {
    const fn outcome(&self) -> Outcome {
        match self {
            Self::Returned(_, Reason::NoClosedPlace | Reason::NotPrepared) => {
                Outcome::FailedOnTheComputer
            }
            Self::NoCheck
            | Self::Ended(..)
            | Self::Returned(_, Reason::CodeNotHere | Reason::CodeNotPlaced) => Outcome::DidNotFail,
        }
    }
}

#[must_use]
pub fn folder_of_the_checks(own: &OwnFolder) -> OwnFolder {
    own.folder(FOLDER)
}

#[must_use]
pub fn run_of_this_computer(own: &OwnFolder) -> Detached {
    Detached::known_by_its_lock(folder_of_the_checks(own), NAME_OF_THE_LOCK)
}

fn end_what_is_left_in(place: &Path) {
    for _ in 0..TRIES_TO_END_WHAT_IS_LEFT {
        let left = processes_of_the_place(place);
        if left.is_empty() {
            return;
        }
        for process in left {
            match kill(Pid::from_raw(process), Signal::SIGKILL) {
                Ok(()) | Err(_) => {}
            }
        }
        thread::sleep(PAUSE_BETWEEN_TRIES);
    }
}

fn clear(folder: &Path) -> Result<(), Failure> {
    if let Ok(place) = fs::canonicalize(folder) {
        end_what_is_left_in(&place);
    }
    closed_place::remove(folder).map_err(|cause| Failure::LeftBehind(folder.to_owned(), cause))
}

fn clear_what_a_stopped_run_left_in(checks: &OwnFolder) -> Result<(), Failure> {
    checks
        .names()
        .map_err(Failure::FolderNotRead)?
        .iter()
        .filter_map(|name| Identifier::of(name.to_str()?))
        .try_for_each(|id| clear(&checks.file(id.text())))
}

fn is_shown(character: char) -> bool {
    ['\n', '\t'].contains(&character) || !character.is_control()
}

fn last_of_the_text_in(bytes: &[u8]) -> String {
    let text: String = String::from_utf8_lossy(bytes)
        .chars()
        .filter(|character| is_shown(*character))
        .collect();
    let start = text.ceil_char_boundary(text.len().saturating_sub(MOST_BYTES_OF_AN_OUTPUT));
    text.split_at(start).1.to_owned()
}

fn status_to_tell(status: ExitStatus) -> Option<u8> {
    status
        .code()
        .or_else(|| {
            status
                .signal()
                .map(|signal| FIRST_STATUS_AFTER_A_SIGNAL + signal)
        })
        .and_then(|status| u8::try_from(status).ok())
}

fn end_of_the_command(at_work: &mut CheckAtWork) -> Result<EndOfACheck, NoCode> {
    let mut command = at_work.place.command(&at_work.check.command);
    let mut step = Step::begun_with(&mut command, at_work.check.time)?;
    let exit_status = match step.end(&mut at_work.told)? {
        End::WithStatus(status) => status_to_tell(status),
        End::PastItsLimits => None,
        End::TheCheckIsOver => return Err(NoCode::TheCheckIsOver),
    };
    Ok(EndOfACheck::Ended {
        exit_status,
        output: last_of_the_text_in(&step.last_of_the_output(MOST_BYTES_OF_AN_OUTPUT)?),
    })
}

fn look_at_the_place(at_work: &mut CheckAtWork) -> Result<(), NoCode> {
    let mut nothing = at_work.place.command(&["true".to_owned()]);
    match at_work.does(&mut nothing) {
        Ok(false) | Err(NoCode::Returned(_)) => Err(NoCode::Returned(Reason::NoClosedPlace)),
        Ok(true) => Ok(()),
        Err(NoCode::TheCheckIsOver) => Err(NoCode::TheCheckIsOver),
    }
}

fn end_to_tell_of(at_work: &mut CheckAtWork) -> Option<EndOfACheck> {
    let end = look_at_the_place(at_work)
        .and_then(|()| at_work.put_its_code_in_place())
        .and_then(|()| end_of_the_command(at_work));
    match end {
        Ok(end) => Some(end),
        Err(NoCode::Returned(reason)) => Some(EndOfACheck::Returned { reason }),
        Err(NoCode::TheCheckIsOver) => None,
    }
}

struct Computer {
    checks: OwnFolder,
    home: PathBuf,
    repositories: Vec<CheckedRepository>,
}

impl Computer {
    fn repository_of(&self, check: &Check) -> Result<&CheckedRepository, Failure> {
        self.repositories
            .iter()
            .find(|repository| repository.name == check.name)
            .ok_or_else(|| Failure::OfAnotherRepository(check.id.clone()))
    }

    fn run(&self, check: Check, mut told: ToldCheck) -> Result<Notice, Failure> {
        let id = check.id.clone();
        let repository = self.repository_of(&check)?;
        if !told.goes_on() {
            return Err(Failure::IsOver(id));
        }
        let folder = self.checks.file(id.text());
        let made = ClosedPlace::made_in(&folder, &self.home, &repository.reads);
        let (end, mut told) = if let Ok(place) = made {
            let mut at_work = CheckAtWork {
                check,
                checkout: repository.folder.clone(),
                place,
                told,
            };
            (end_to_tell_of(&mut at_work), at_work.told)
        } else {
            let reason = Reason::NotPrepared;
            (Some(EndOfACheck::Returned { reason }), told)
        };
        let cleared = clear(&folder);
        let end = end.ok_or_else(|| Failure::IsOver(id.clone()))?;
        match told.tell_the_end(&end, thread::sleep) {
            Reception::Taken => {}
            Reception::IsOver => return Err(Failure::IsOver(id)),
            Reception::NotTaken => return Err(Failure::EndNotTaken(id)),
        }
        cleared.map(|()| match end {
            EndOfACheck::Ended { exit_status, .. } => Notice::Ended(id, exit_status),
            EndOfACheck::Returned { reason } => Notice::Returned(id, reason),
        })
    }
}

struct Round {
    end: Result<Notice, Failure>,
    seconds_named_by_the_server: Option<u64>,
}

impl Round {
    const fn that_asked_nothing(cause: Failure) -> Self {
        Self {
            end: Err(cause),
            seconds_named_by_the_server: None,
        }
    }

    fn of(computer: &Computer, mut server: Server) -> Self {
        if let Err(cause) = clear_what_a_stopped_run_left_in(&computer.checks) {
            return Self::that_asked_nothing(cause);
        }
        let names = computer
            .repositories
            .iter()
            .map(|repository| repository.name.clone())
            .collect();
        let given = next_check(&mut server, names);
        let seconds_named_by_the_server = server.seconds_of_the_pause_named_last();
        let end = match given {
            Ok(Some(check)) => {
                let told = ToldCheck::given_at(Instant::now(), server, check.id.clone());
                computer.run(check, told)
            }
            Ok(None) => Ok(Notice::NoCheck),
            Err(cause) => Err(Failure::NoCheckRead(cause)),
        };
        Self {
            end,
            seconds_named_by_the_server,
        }
    }

    fn met(&self) -> Met {
        let (outcome, text) = match &self.end {
            Ok(notice) => (notice.outcome(), notice.to_string()),
            Err(cause) => (cause.outcome(), cause.to_string()),
        };
        Met {
            outcome,
            seconds_named_by_the_server: self.seconds_named_by_the_server,
            text,
        }
    }
}

pub fn run(own: &OwnFolder, home: PathBuf) -> Result<Notice, Failure> {
    let settings = settings::of_this_computer(own).map_err(Failure::Settings)?;
    if settings.checks.is_empty() {
        return Err(Failure::NoRepositoryNamed(settings::file_of(own)));
    }
    let _held_until_the_end = run_of_this_computer(own)
        .lock()
        .map_err(Failure::NotLocked)?
        .ok_or(Failure::AnotherCheckIsAtWork)?;
    let computer = Computer {
        checks: folder_of_the_checks(own),
        home,
        repositories: settings.checks,
    };
    let began = LastRound::on_this_computer(&computer.checks)
        .followed_by_one_that_began_at(SystemTime::now());
    began
        .write(&computer.checks)
        .map_err(Failure::RoundNotKept)?;
    let round = match key::of_this_computer(own) {
        Ok(key) => Round::of(&computer, Server::at(settings.server, key)),
        Err(cause) => Round::that_asked_nothing(Failure::Key(cause)),
    };
    let kept = began
        .that_ended_at(SystemTime::now(), round.met())
        .write(&computer.checks)
        .map_err(Failure::RoundNotKept);
    let notice = round.end?;
    kept.map(|()| notice)
}
