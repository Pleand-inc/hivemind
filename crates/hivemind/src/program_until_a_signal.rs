use std::io;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use crate::ending_signals::{EndingSignal, EndingSignals};
use crate::program::{OutputWithoutAName, end_with_its_group, start_in_a_group_of_its_own};

const PAUSE_BETWEEN_LOOKS: Duration = Duration::from_millis(5);

#[derive(Debug)]
pub enum Failure {
    NotRun(io::Error),
    NotOverWithin(Duration),
    Signal(EndingSignal),
}

pub struct Ended {
    pub succeeded: bool,
    pub output: Vec<u8>,
}

impl From<io::Error> for Failure {
    fn from(cause: io::Error) -> Self {
        Self::NotRun(cause)
    }
}

fn has_succeeded(
    program: &mut Child,
    longest: Duration,
    signals: &EndingSignals,
) -> Result<bool, Failure> {
    let began = Instant::now();
    loop {
        if let Some(status) = program.try_wait()? {
            return Ok(status.success());
        }
        if began.elapsed() >= longest {
            return Err(Failure::NotOverWithin(longest));
        }
        if let Some(signal) = signals.one_within(PAUSE_BETWEEN_LOOKS) {
            return Err(Failure::Signal(signal));
        }
    }
}

pub fn run(
    command: &mut Command,
    longest: Duration,
    signals: &EndingSignals,
) -> Result<Ended, Failure> {
    let output = OutputWithoutAName::new()?;
    let mut program = start_in_a_group_of_its_own(output.for_a_program()?, command)?;
    let succeeded = has_succeeded(&mut program, longest, signals);
    if succeeded.is_err() {
        match end_with_its_group(&mut program) {
            Ok(_) | Err(_) => {}
        }
    }
    Ok(Ended {
        succeeded: succeeded?,
        output: output.written_until_now()?,
    })
}
