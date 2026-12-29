use std::fmt;
use std::fs::File;
use std::time::Duration;

use crate::own_folder::{self, OwnFolder};
use crate::record::{self, Record};
use crate::requests::{self, Reception, Server, Step};

const LOCK: &str = "telling.lock";
const LONGEST_WAIT_FOR_A_TURN: Duration = Duration::from_secs(60);

#[derive(Debug)]
pub enum Failure {
    NotTaken(requests::Failure),
    AnswerNotKept(record::Failure),
}

pub enum Told {
    Nothing,
    Taken,
    GivenUp(Step),
}

pub struct Telling {
    pub given_up: Vec<Step>,
    pub end: Result<(), Failure>,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotTaken(cause) => cause.fmt(formatter),
            Self::AnswerNotKept(cause) => write!(
                formatter,
                "The server answered, and its answer could not be written down. {cause}"
            ),
        }
    }
}

pub fn turn(own: &OwnFolder) -> Result<Option<File>, own_folder::Failure> {
    own.lock_within(LONGEST_WAIT_FOR_A_TURN, LOCK)
}

pub fn turn_that_is_free(own: &OwnFolder) -> Result<Option<File>, own_folder::Failure> {
    own.lock_unless_held(LOCK)
}

pub fn tell_the_first(
    server: &mut Server,
    own: &OwnFolder,
    record: &mut Record,
) -> Result<Told, Failure> {
    let Some(step) = record.first_step_that_waits() else {
        return Ok(Told::Nothing);
    };
    let reception = server.tell(&step, &record.id).map_err(Failure::NotTaken)?;
    let answered = record.with_the_first_step_that_waits_told();
    answered.write(own).map_err(Failure::AnswerNotKept)?;
    *record = answered;
    Ok(match reception {
        Reception::Taken => Told::Taken,
        Reception::NotOfThisComputer => Told::GivenUp(step),
    })
}

pub fn tell(server: &mut Server, own: &OwnFolder, record: &mut Record) -> Telling {
    let mut given_up = Vec::new();
    let end = loop {
        match tell_the_first(server, own, record) {
            Ok(Told::Nothing) => break Ok(()),
            Ok(Told::Taken) => {}
            Ok(Told::GivenUp(step)) => given_up.push(step),
            Err(cause) => break Err(cause),
        }
    };
    Telling { given_up, end }
}
