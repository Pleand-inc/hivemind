use std::env;
use std::fmt;
use std::io;
use std::time::{Duration, Instant};

use crate::ending_signals::{EndingSignal, EndingSignals};
use crate::identifier::Identifier;
use crate::key;
use crate::one_line::in_one_line;
use crate::own_folder::OwnFolder;
use crate::requests::{LONGEST_WAIT, Server};
use crate::sent_check::{Reception, Refusal, SentCheck, State, Told, WhatIsSent};
use crate::sent_code::{self, MOST_BYTES_OF_A_BUNDLE};
use crate::settings;
use crate::watch::Clock;

const TIME_BETWEEN_TWO_REQUESTS: Duration = Duration::from_secs(5);
const TRIES_TO_SEND: u32 = 3;
const LONGEST_WAIT_FOR_A_COMPUTER: Duration = Duration::from_secs(120);
const LONGEST_TIME_WITHOUT_A_STATE: Duration = Duration::from_secs(600);
const LONGEST_CANCELING_AFTER_A_SIGNAL: Duration = Duration::from_secs(3);
const STATUS_WITHOUT_AN_END: u8 = 75;
const STATUS_OF_AN_ENDED_COMMAND: u8 = 124;
const WAITS: &str = "The check waits for another computer.";
const CAN_GO_ON: &str = "The server did not take the end of the check. When it has the check, the check can go on at the other computer until its time is over.";

#[derive(Clone, Debug)]
pub struct Order {
    pub organization: String,
    pub command: Vec<String>,
    pub ends_after_seconds: u64,
}

#[derive(Debug)]
pub struct End {
    pub exit_status: Option<u8>,
    pub output: String,
}

#[derive(Debug)]
pub enum Failure {
    Settings(settings::Failure),
    Key(key::Failure),
    FolderNotKnown(io::Error),
    Code(sent_code::Failure),
    NotPutIntoJson(serde_json::Error),
    Refused(Refusal, String),
    NotTaken,
    NoComputerCame,
    NoStateTold,
    Returned(String),
    Lost,
    CanceledByAnother,
    NotThere,
    Signal(EndingSignal),
}

pub struct CheckToSend {
    pub check: SentCheck,
    pub organization: String,
    pub body: String,
}

fn sentence_on(reason: &str) -> String {
    match reason {
        "no-closed-place" => "it has no closed place for a check".to_owned(),
        "code-not-here" => {
            "a commit of the check is neither in its checkout nor at the remote".to_owned()
        }
        "code-not-placed" => "it could not write the files of the check".to_owned(),
        "not-prepared" => "a folder or a program of it failed".to_owned(),
        another => format!("it gave the reason {}", in_one_line(another)),
    }
}

fn sentence_of_a_refusal(refusal: &Refusal, organization: &str) -> String {
    let organization = in_one_line(organization);
    match refusal {
        Refusal::NoComputer => format!(
            "No other computer of {organization} takes checks of this repository now. One does while a session of Claude Code is open on it, or at `hivemind check take`, when \"checks\" of its settings names the repository."
        ),
        Refusal::NoDatabase => format!(
            "The organization {organization} has no database, and the checks stand there. Who manages the organization connects one in its settings on the web."
        ),
        Refusal::UnknownOrganization => format!(
            "The server knows no organization {organization} of this person. `--organization` takes its name or its identifier."
        ),
        Refusal::AmbiguousOrganization(identifiers) => format!(
            "More than one organization of this person has the name {organization}. `--organization` takes the identifier of one: {}.",
            in_one_line(&identifiers.join(" or "))
        ),
        Refusal::TooLarge => format!(
            "The check is too large for the server. What the remote lacks can have {MOST_BYTES_OF_A_BUNDLE} bytes, and a push makes it smaller."
        ),
        Refusal::ForAnotherReason(code) => {
            format!("The server refused it with the word {}.", in_one_line(code))
        }
        Refusal::WithoutAWord(status) => {
            format!("The server refused it with the status {}.", status.as_u16())
        }
    }
}

impl fmt::Display for End {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.exit_status {
            Some(status) => write!(formatter, "The check ended with the status {status}."),
            None => formatter.write_str(
                "The check was ended, because its time was over or its output too large.",
            ),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(signal) = self.signal() {
            return write!(formatter, "{signal} came before the check was over.");
        }
        let why = match self {
            Self::Settings(cause) => cause.to_string(),
            Self::Key(cause) => cause.to_string(),
            Self::FolderNotKnown(cause) => {
                format!("The folder of the command could not be read: {cause}")
            }
            Self::Code(cause) => cause.to_string(),
            Self::NotPutIntoJson(cause) => format!("The check could not be put into JSON: {cause}"),
            Self::Refused(refusal, organization) => sentence_of_a_refusal(refusal, organization),
            Self::NotTaken => {
                format!("The server did not take the check in {TRIES_TO_SEND} tries.")
            }
            Self::NoComputerCame => format!(
                "The check waited for {} minutes, and no computer took it.",
                LONGEST_WAIT_FOR_A_COMPUTER.as_secs() / 60
            ),
            Self::NoStateTold => format!(
                "For {} minutes the server did not tell how far the check is.",
                LONGEST_TIME_WITHOUT_A_STATE.as_secs() / 60
            ),
            Self::Returned(reason) => {
                format!("The other computer gave it back: {}.", sentence_on(reason))
            }
            Self::Lost => "The other computer told nothing more of it.".to_owned(),
            Self::CanceledByAnother => "It was canceled, and not by this command.".to_owned(),
            Self::NotThere => "The server does not have it any more.".to_owned(),
            Self::Signal(signal) => signal.to_string(),
        };
        write!(
            formatter,
            "No other computer ran the command to its end. {why}"
        )
    }
}

impl End {
    #[must_use]
    pub fn status(&self) -> u8 {
        self.exit_status.unwrap_or(STATUS_OF_AN_ENDED_COMMAND)
    }

    fn told_by(exit_status: Option<u8>, output: &str) -> Self {
        Self {
            exit_status,
            output: output
                .chars()
                .filter(|character| ['\n', '\t'].contains(character) || !character.is_control())
                .collect(),
        }
    }
}

impl Failure {
    const fn signal(&self) -> Option<EndingSignal> {
        match self {
            Self::Signal(signal) | Self::Code(sent_code::Failure::Signal(signal)) => Some(*signal),
            Self::Settings(_)
            | Self::Key(_)
            | Self::FolderNotKnown(_)
            | Self::Code(_)
            | Self::NotPutIntoJson(_)
            | Self::Refused(..)
            | Self::NotTaken
            | Self::NoComputerCame
            | Self::NoStateTold
            | Self::Returned(_)
            | Self::Lost
            | Self::CanceledByAnother
            | Self::NotThere => None,
        }
    }

    #[must_use]
    pub fn status(&self) -> u8 {
        self.signal()
            .map_or(STATUS_WITHOUT_AN_END, EndingSignal::status)
    }

    const fn longest_canceling(&self) -> Option<Duration> {
        match self {
            Self::Signal(_) => Some(LONGEST_CANCELING_AFTER_A_SIGNAL),
            Self::NotTaken | Self::NoComputerCame | Self::NoStateTold => Some(LONGEST_WAIT),
            Self::Settings(_)
            | Self::Key(_)
            | Self::FolderNotKnown(_)
            | Self::Code(_)
            | Self::NotPutIntoJson(_)
            | Self::Refused(..)
            | Self::Returned(_)
            | Self::Lost
            | Self::CanceledByAnother
            | Self::NotThere => None,
        }
    }
}

struct Said {
    that_it_waits: bool,
    that_it_runs: bool,
}

impl Said {
    fn line_on(&mut self, state: &State) -> Option<String> {
        match state {
            State::Waiting if !self.that_it_waits => {
                self.that_it_waits = true;
                Some(WAITS.to_owned())
            }
            State::Running { computer } if !self.that_it_runs => {
                self.that_it_runs = true;
                Some(format!("The check runs on {}.", in_one_line(computer)))
            }
            State::Waiting
            | State::Running { .. }
            | State::Ended { .. }
            | State::Returned { .. }
            | State::Canceled
            | State::Lost => None,
        }
    }
}

impl CheckToSend {
    fn is_taken(
        &mut self,
        clock: &Clock<impl Fn() -> Instant, impl Fn(Duration) -> Option<EndingSignal>>,
    ) -> Result<(), Failure> {
        for tried in 1..=TRIES_TO_SEND {
            match self.check.send(&self.organization, &self.body) {
                Reception::Taken => return Ok(()),
                Reception::Refused(refusal) => {
                    return Err(Failure::Refused(refusal, self.organization.clone()));
                }
                Reception::Failed => {
                    let pause = if tried < TRIES_TO_SEND {
                        TIME_BETWEEN_TWO_REQUESTS
                    } else {
                        Duration::ZERO
                    };
                    if let Some(signal) = (clock.pause)(pause) {
                        return Err(Failure::Signal(signal));
                    }
                }
            }
        }
        Err(Failure::NotTaken)
    }

    fn end_told(
        &mut self,
        clock: &Clock<impl Fn() -> Instant, impl Fn(Duration) -> Option<EndingSignal>>,
        say: &mut impl FnMut(&str),
    ) -> Result<End, Failure> {
        let mut said = Said {
            that_it_waits: false,
            that_it_runs: false,
        };
        let taken = (clock.now)();
        let mut told = taken;
        loop {
            if let Some(signal) = (clock.pause)(TIME_BETWEEN_TWO_REQUESTS) {
                return Err(Failure::Signal(signal));
            }
            let state = self.check.state();
            let now = (clock.now)();
            let state = match state {
                Told::State(state) => state,
                Told::NotThere => return Err(Failure::NotThere),
                Told::Nothing if now.duration_since(told) >= LONGEST_TIME_WITHOUT_A_STATE => {
                    return Err(Failure::NoStateTold);
                }
                Told::Nothing => continue,
            };
            told = now;
            if let Some(line) = said.line_on(&state) {
                say(&line);
            }
            match state {
                State::Waiting if now.duration_since(taken) >= LONGEST_WAIT_FOR_A_COMPUTER => {
                    return Err(Failure::NoComputerCame);
                }
                State::Waiting | State::Running { .. } => {}
                State::Ended {
                    exit_status,
                    output,
                } => return Ok(End::told_by(exit_status, &output)),
                State::Returned { reason } => return Err(Failure::Returned(reason)),
                State::Canceled => return Err(Failure::CanceledByAnother),
                State::Lost => return Err(Failure::Lost),
            }
        }
    }

    pub fn end(
        &mut self,
        clock: &Clock<impl Fn() -> Instant, impl Fn(Duration) -> Option<EndingSignal>>,
        say: &mut impl FnMut(&str),
    ) -> Result<End, Failure> {
        let end = match self.is_taken(clock) {
            Ok(()) => self.end_told(clock, say),
            Err(cause) => Err(cause),
        };
        if let Err(cause) = &end
            && let Some(longest) = cause.longest_canceling()
            && !self.check.is_canceled_within(longest)
        {
            say(CAN_GO_ON);
        }
        end
    }
}

pub fn made_for(
    order: &Order,
    own: &OwnFolder,
    signals: &EndingSignals,
) -> Result<CheckToSend, Failure> {
    let settings = settings::of_this_computer(own).map_err(Failure::Settings)?;
    let key = key::of_this_computer(own).map_err(Failure::Key)?;
    let folder = env::current_dir().map_err(Failure::FolderNotKnown)?;
    let code = sent_code::of_the_checkout_around(&folder, signals).map_err(Failure::Code)?;
    let body = serde_json::to_string(&WhatIsSent {
        command: order.command.clone(),
        ends_after_seconds: order.ends_after_seconds,
        code,
    })
    .map_err(Failure::NotPutIntoJson)?;
    Ok(CheckToSend {
        check: SentCheck::of(
            &Identifier::made_at_random(),
            Server::at(settings.server, key),
        ),
        organization: order.organization.clone(),
        body,
    })
}
