use std::ffi::OsStr;
use std::fmt;

use crate::identifier::Identifier;
use crate::key;
use crate::name_of_a_work::NameOfAWork;
use crate::own_folder::{self, OwnFolder};
use crate::pull_request::{AnotherForm, PullRequest};
use crate::record::{self, Record};
use crate::requests::{End, Server, SessionStep, Step};
use crate::settings::{self, Settings};
use crate::steps::Keeping;
use crate::waiting_steps;

const WHO_TELLS_IT: &str = "hivemind tells it later, and this command need not be run again.";

#[derive(Debug)]
pub enum Unsent {
    Settings(settings::Failure),
    Key(key::Failure),
    NotTold(waiting_steps::Failure),
}

#[derive(Debug)]
pub enum Failure {
    AnotherAddress(AnotherForm),
    NameInPlaceOfAnIdentifier(NameOfAWork),
    NotLocked(own_folder::Failure),
    HivemindIsAtWork,
    Record(record::Failure),
    NoSession(Identifier),
    EndedBefore(Identifier, End),
    NotKept(Identifier, record::Failure),
    Waits(Identifier, Unsent),
    AnotherStepWaits(Identifier, Unsent),
    WorkOfAnotherComputer(Identifier),
}

#[derive(Debug)]
pub enum Notice {
    ToldBefore(Identifier),
}

impl fmt::Display for Unsent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Settings(cause) => cause.fmt(formatter),
            Self::Key(cause) => cause.fmt(formatter),
            Self::NotTold(cause) => cause.fmt(formatter),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AnotherAddress(form) => write!(formatter, "Nothing was told. {form}"),
            Self::NameInPlaceOfAnIdentifier(name) => {
                let name = name.text();
                write!(
                    formatter,
                    "{name} is the name of a work, and this command takes the identifier of a work that was handed over. `hivemind work note {name} --branch <repository>:<branch>` notes the branch of a work that has a name, `hivemind work release {name}` gives it back, and `hivemind work complete {name}` completes it."
                )
            }
            Self::NotLocked(cause) => cause.fmt(formatter),
            Self::HivemindIsAtWork => formatter.write_str(
                "hivemind is at work on this computer, and the step was not kept. Run this command again.",
            ),
            Self::Record(cause) => cause.fmt(formatter),
            Self::NoSession(id) => write!(
                formatter,
                "No session was started for the work {}, so it has no step to tell.",
                id.text()
            ),
            Self::EndedBefore(id, end) => write!(
                formatter,
                "The work {} ended as {} before, and no step comes after its end.",
                id.text(),
                match end {
                    End::Completed => "completed",
                    End::Failed => "failed",
                }
            ),
            Self::NotKept(id, cause) => write!(
                formatter,
                "The step of the work {} was not kept, and nothing was told. {cause}",
                id.text()
            ),
            Self::Waits(id, cause) => write!(
                formatter,
                "The step of the work {} is kept and waits. {WHO_TELLS_IT} {cause}",
                id.text()
            ),
            Self::AnotherStepWaits(id, cause) => write!(
                formatter,
                "This step of the work {} was told before. Another step of the work is kept and waits. {WHO_TELLS_IT} {cause}",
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
            Self::ToldBefore(id) => write!(
                formatter,
                "This step of the work {} was told before.",
                id.text()
            ),
        }
    }
}

pub fn server_of_this_computer(own: &OwnFolder) -> Result<Server, Unsent> {
    server_with(settings::of_this_computer(own), own)
}

pub fn server_with(
    settings: Result<Settings, settings::Failure>,
    own: &OwnFolder,
) -> Result<Server, Unsent> {
    let settings = settings.map_err(Unsent::Settings)?;
    let key = key::of_this_computer(own).map_err(Unsent::Key)?;
    Ok(Server::at(settings.server, key))
}

fn tell_the_step(own: &OwnFolder, mut record: Record, step: SessionStep) -> Result<(), Failure> {
    let mut server =
        server_of_this_computer(own).map_err(|cause| Failure::Waits(record.id.clone(), cause))?;
    let telling = waiting_steps::tell(&mut server, own, &mut record);
    if !record.steps.have_told(&step) {
        return telling
            .end
            .map_err(|cause| Failure::Waits(record.id, Unsent::NotTold(cause)));
    }
    if telling.given_up.contains(&Step::OfTheSession(step)) {
        return Err(Failure::WorkOfAnotherComputer(record.id));
    }
    Ok(())
}

fn tell_the_other_steps(own: &OwnFolder, mut record: Record) -> Result<Notice, Failure> {
    if record.first_step_that_waits().is_some() {
        let mut server = server_of_this_computer(own)
            .map_err(|cause| Failure::AnotherStepWaits(record.id.clone(), cause))?;
        waiting_steps::tell(&mut server, own, &mut record)
            .end
            .map_err(|cause| {
                Failure::AnotherStepWaits(record.id.clone(), Unsent::NotTold(cause))
            })?;
    }
    Ok(Notice::ToldBefore(record.id))
}

fn tell(own: &OwnFolder, word: &OsStr, step: SessionStep) -> Result<Option<Notice>, Failure> {
    if let Some(Ok(name)) = word.to_str().map(NameOfAWork::of) {
        return Err(Failure::NameInPlaceOfAnIdentifier(name));
    }
    let _held_until_the_end = waiting_steps::turn(own)
        .map_err(Failure::NotLocked)?
        .ok_or(Failure::HivemindIsAtWork)?;
    let mut record = record::called(own, word).map_err(Failure::Record)?;
    if !record.may_have_a_session() {
        return Err(Failure::NoSession(record.id));
    }
    match record.steps.keep(&step) {
        Keeping::New => {
            record
                .write(own)
                .map_err(|cause| Failure::NotKept(record.id.clone(), cause))?;
            tell_the_step(own, record, step).map(|()| None)
        }
        Keeping::Waits => tell_the_step(own, record, step).map(|()| None),
        Keeping::ToldBefore => tell_the_other_steps(own, record).map(Some),
        Keeping::EndedBefore(end) => Err(Failure::EndedBefore(record.id, end)),
    }
}

pub fn a_pull_request(
    own: &OwnFolder,
    word: &OsStr,
    address: &OsStr,
) -> Result<Option<Notice>, Failure> {
    let address = address
        .to_str()
        .map(str::to_owned)
        .ok_or(AnotherForm)
        .and_then(PullRequest::try_from)
        .map_err(Failure::AnotherAddress)?;
    tell(own, word, SessionStep::PullRequestOpened { address })
}

pub fn that_a_work_is_completed(own: &OwnFolder, word: &OsStr) -> Result<Option<Notice>, Failure> {
    tell(own, word, SessionStep::WorkCompleted)
}

pub fn that_a_work_failed(own: &OwnFolder, word: &OsStr) -> Result<Option<Notice>, Failure> {
    tell(own, word, SessionStep::WorkFailed)
}
