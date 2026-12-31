use std::fmt;
use std::time::{Duration, Instant};

use http::StatusCode;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::check::{self, AnswerToAnAsk, Check};
use crate::checked_repository::NamedRepository;
use crate::identifier::Identifier;
use crate::requests::{self, LONGEST_WAIT, Method, Request, Server, WholeAnswer};

const MOST_BYTES_OF_A_CHECK: u64 = 4_300_000;
const TIME_BETWEEN_TWO_WORDS: Duration = Duration::from_secs(20);
const TRIES_TO_TELL_AN_END: u32 = 31;
const TELLS_THAT_IT_RUNS: &str = r#"{"state":"running"}"#;
const STATE_WHILE_IT_RUNS: &str = "running";

#[derive(Debug)]
pub enum Failure {
    NotAsked(requests::Failure),
    Unreadable(check::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAsked(cause) => cause.fmt(formatter),
            Self::Unreadable(cause) => write!(
                formatter,
                "The server gave a check that cannot be read: its {cause}."
            ),
        }
    }
}

#[derive(Serialize)]
struct Ask {
    kinds: [&'static str; 1],
    checks: Vec<NamedRepository>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    NoClosedPlace,
    CodeNotHere,
    CodeNotPlaced,
    NotPrepared,
}

#[derive(Debug, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum EndOfACheck {
    #[serde(rename_all = "camelCase")]
    Ended {
        exit_status: Option<u8>,
        output: String,
    },
    Returned {
        reason: Reason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reception {
    Taken,
    IsOver,
    NotTaken,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct StateOfACheck {
    state: String,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct AnswerToAWord {
    check: StateOfACheck,
    #[serde(flatten)]
    _others: IgnoredAny,
}

impl Reason {
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::NoClosedPlace => "this computer has no closed place for it",
            Self::CodeNotHere => "a commit of it is neither here nor at the remote",
            Self::CodeNotPlaced => "its files could not be written in the closed place",
            Self::NotPrepared => "a folder or a program of this computer failed",
        }
    }
}

impl EndOfACheck {
    const fn state(&self) -> &'static str {
        match self {
            Self::Ended { .. } => "ended",
            Self::Returned { .. } => "returned",
        }
    }
}

pub fn next_check(
    server: &mut Server,
    checks: Vec<NamedRepository>,
) -> Result<Option<Check>, Failure> {
    let ask = Ask {
        kinds: [check::KIND],
        checks,
    };
    let body = serde_json::to_string(&ask)
        .map_err(|cause| Failure::NotAsked(requests::Failure::NotPutIntoJson(cause)))?;
    let request = Request {
        method: Method::Post(body),
        path: "/holds".to_owned(),
    };
    let answer = server
        .answer_of_at_most(MOST_BYTES_OF_A_CHECK, request)
        .map_err(Failure::NotAsked)?;
    if answer.status != StatusCode::OK {
        return Err(Failure::NotAsked(requests::Failure::AnotherStatus(
            answer.status,
        )));
    }
    let given: AnswerToAnAsk = answer.read().map_err(Failure::NotAsked)?;
    given
        .work
        .map(|check| check.read().map_err(Failure::Unreadable))
        .transpose()
}

fn reception_of(told: &str, answer: &WholeAnswer) -> Reception {
    if [StatusCode::NOT_FOUND, StatusCode::CONFLICT].contains(&answer.status) {
        return Reception::IsOver;
    }
    if !answer.status.is_success() {
        return Reception::NotTaken;
    }
    match answer.read::<AnswerToAWord>() {
        Ok(answer) if answer.check.state != told => Reception::IsOver,
        Ok(_) | Err(_) => Reception::Taken,
    }
}

pub struct ToldCheck {
    server: Server,
    id: Identifier,
    given_at: Instant,
    told_last: Option<Instant>,
}

impl ToldCheck {
    #[must_use]
    pub const fn given_at(given_at: Instant, server: Server, id: Identifier) -> Self {
        Self {
            server,
            id,
            given_at,
            told_last: None,
        }
    }

    #[must_use]
    pub fn time_left_of(&self, whole: Duration) -> Duration {
        whole.saturating_sub(self.given_at.elapsed())
    }

    fn reception_after_telling(&mut self, state: &str, body: &str) -> Reception {
        let request = Request {
            method: Method::Patch(body.to_owned()),
            path: format!("/checks/{}", self.id.text()),
        };
        self.server
            .whole_answer_to(request, LONGEST_WAIT)
            .map_or(Reception::NotTaken, |answer| reception_of(state, &answer))
    }

    pub fn goes_on(&mut self) -> bool {
        let is_to_tell = self
            .told_last
            .is_none_or(|last| last.elapsed() >= TIME_BETWEEN_TWO_WORDS);
        if !is_to_tell {
            return true;
        }
        self.told_last = Some(Instant::now());
        self.reception_after_telling(STATE_WHILE_IT_RUNS, TELLS_THAT_IT_RUNS) != Reception::IsOver
    }

    pub fn tell_the_end(
        &mut self,
        end: &EndOfACheck,
        mut pause: impl FnMut(Duration),
    ) -> Reception {
        let Ok(body) = serde_json::to_string(end) else {
            return Reception::NotTaken;
        };
        for _ in 1..TRIES_TO_TELL_AN_END {
            let reception = self.reception_after_telling(end.state(), &body);
            if reception != Reception::NotTaken {
                return reception;
            }
            pause(TIME_BETWEEN_TWO_WORDS);
        }
        self.reception_after_telling(end.state(), &body)
    }
}
