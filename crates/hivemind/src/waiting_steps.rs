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

pub fn tell(server: &Server, own: &OwnFolder, record: &mut Record) -> Telling {
    let mut given_up = Vec::new();
    let end = loop {
        let Some(step) = record.first_step_that_waits() else {
            break Ok(());
        };
        let reception = match server.tell(&step, &record.id) {
            Ok(reception) => reception,
            Err(cause) => break Err(Failure::NotTaken(cause)),
        };
        let answered = record.with_the_first_step_that_waits_told();
        if let Err(cause) = answered.write(own) {
            break Err(Failure::AnswerNotKept(cause));
        }
        *record = answered;
        match reception {
            Reception::Taken => {}
            Reception::NotOfThisComputer => given_up.push(step),
        }
    };
    Telling { given_up, end }
}
