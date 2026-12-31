use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use http::StatusCode;

use crate::key::{self, COMMAND_THAT_SETS_IT};
use crate::moment::{millisecond_of, second_in_utc_of};
use crate::one_line::{as_a_sentence, in_one_line};
use crate::own_folder;
use crate::own_path;
use crate::requests;
use crate::session_of_a_command;
use crate::settings;

const WHAT_HAPPENED: &str = "hivemind did not reach the record of works. This session does not know its works, and others do not see what it begins.";

#[derive(Debug)]
pub enum Cause {
    OwnFolderNotKnown(own_folder::Failure),
    OwnPathNotKnown(own_path::Failure),
    SessionNotKnown(session_of_a_command::Failure),
    Settings(settings::Failure),
    Key(key::Failure),
    NoListAtTheAddressIn(PathBuf, requests::Failure),
}

impl fmt::Display for Cause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OwnFolderNotKnown(cause) => cause.fmt(formatter),
            Self::OwnPathNotKnown(cause) => cause.fmt(formatter),
            Self::SessionNotKnown(cause) => cause.fmt(formatter),
            Self::Settings(cause) => cause.fmt(formatter),
            Self::Key(cause) => cause.fmt(formatter),
            Self::NoListAtTheAddressIn(_, cause) => cause.fmt(formatter),
        }
    }
}

fn on_the_session(cause: &session_of_a_command::Failure) -> String {
    let what_to_do = match cause {
        session_of_a_command::Failure::NoSession => {
            "The newest release of hivemind may know this version of Claude Code."
        }
        session_of_a_command::Failure::SessionOfTwoWorks(..) => "Begin a new session.",
        session_of_a_command::Failure::RecordsNotListed(_) => "Make it a folder that you can read.",
    };
    format!("{} {what_to_do}", as_a_sentence(cause))
}

fn on_the_settings(cause: &settings::Failure) -> String {
    match cause {
        settings::Failure::NotRead(file, reason) if reason.kind() == ErrorKind::NotFound => {
            format!(
                "There is no {}. Write it as the README.md of hivemind says, or take the hook out: hivemind hook remove",
                file.display()
            )
        }
        settings::Failure::NotRead(..)
        | settings::Failure::NoObject(..)
        | settings::Failure::UnknownKey(..)
        | settings::Failure::MissingKey(..)
        | settings::Failure::AnotherForm(..) => {
            format!("{} Correct that file.", as_a_sentence(cause))
        }
    }
}

fn on_the_key(cause: &key::Failure) -> String {
    match cause {
        key::Failure::NotSet(_) | key::Failure::InputIsATerminal => cause.to_string(),
        key::Failure::InputNotRead(_)
        | key::Failure::InputIsNoKey
        | key::Failure::NotKept(_)
        | key::Failure::NotRead(..)
        | key::Failure::FileHoldsNoKey(_) => format!(
            "{} Set the key again: {COMMAND_THAT_SETS_IT}",
            as_a_sentence(cause)
        ),
    }
}

fn on_the_answer(cause: &requests::Failure, settings: &Path) -> Option<String> {
    match cause {
        requests::Failure::AnotherStatus(StatusCode::UNAUTHORIZED) => Some(format!(
            "The server does not take the key of this computer (status 401). Set the one that the server gave it: {COMMAND_THAT_SETS_IT}"
        )),
        requests::Failure::AnotherStatus(status)
            if *status == StatusCode::NOT_FOUND || status.is_redirection() =>
        {
            Some(format!(
                r#"No record of works stands at the address in {} (status {}). Correct "server" there."#,
                settings.display(),
                status.as_u16()
            ))
        }
        requests::Failure::NoRecordKept => Some(format!(
            r#"The server at the address in {} keeps no record of works. Write "remind": false into that file."#,
            settings.display()
        )),
        requests::Failure::AnotherStatus(_)
        | requests::Failure::NotPutIntoJson(_)
        | requests::Failure::NoAnswerWithin(_)
        | requests::Failure::NoAnswer(_)
        | requests::Failure::TooLarge(_)
        | requests::Failure::NoJson(_)
        | requests::Failure::AnotherForm(_)
        | requests::Failure::AnotherValue(_) => None,
    }
}

fn what_the_person_can_mend(cause: &Cause) -> Option<String> {
    match cause {
        Cause::OwnFolderNotKnown(cause) => Some(as_a_sentence(cause)),
        Cause::OwnPathNotKnown(cause) => Some(as_a_sentence(cause)),
        Cause::SessionNotKnown(cause) => Some(on_the_session(cause)),
        Cause::Settings(cause) => Some(on_the_settings(cause)),
        Cause::Key(cause) => Some(on_the_key(cause)),
        Cause::NoListAtTheAddressIn(settings, cause) => on_the_answer(cause, settings),
    }
}

#[must_use]
pub fn line_on(cause: &Cause, met_at: SystemTime) -> Option<String> {
    let at_the_time = second_in_utc_of(millisecond_of(met_at))
        .map_or_else(String::new, |time| format!("At {time} "));
    what_the_person_can_mend(cause)
        .map(|sentences| in_one_line(&format!("{at_the_time}{WHAT_HAPPENED} {sentences}")))
}
