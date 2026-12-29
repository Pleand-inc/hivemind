use std::fmt;
use std::time::Duration;

use http::header::RETRY_AFTER;
use http::{HeaderValue, Response, StatusCode};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, Body};

use crate::address::Address;
use crate::identifier::Identifier;
use crate::key::Key;
use crate::pull_request::PullRequest;

const LONGEST_WAIT: Duration = Duration::from_secs(10);
const MOST_BYTES_OF_AN_ANSWER: u64 = 1_000_000;
const KIND: &str = "session";
const QUESTION: &str = r#"{"kinds":["session"]}"#;

#[derive(Clone, Copy, Debug)]
pub enum Field {
    Id,
    Kind,
    Asks,
}

#[derive(Debug)]
pub enum Failure {
    NoAnswer(ureq::Error),
    AnotherStatus(StatusCode),
    TooLarge,
    NoJson(serde_json::Error),
    AnotherForm(serde_json::Error),
    AnotherValue(Field),
}

impl fmt::Display for Field {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Id => "\"id\" is no UUID in lower case with its four hyphens",
            Self::Kind => "\"kind\" is not \"session\"",
            Self::Asks => "\"asks\" is empty",
        })
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAnswer(ureq::Error::Timeout(_)) => write!(
                formatter,
                "The server gave no answer within {} seconds.",
                LONGEST_WAIT.as_secs()
            ),
            Self::NoAnswer(cause) => write!(formatter, "The server gave no answer: {cause}"),
            Self::AnotherStatus(status) => write!(
                formatter,
                "The server answered with the status {}.",
                status.as_u16()
            ),
            Self::TooLarge => write!(
                formatter,
                "The answer of the server is larger than {MOST_BYTES_OF_AN_ANSWER} bytes."
            ),
            Self::NoJson(place) => write!(
                formatter,
                "The answer of the server is no JSON: it breaks off or goes wrong at line {}, column {}.",
                place.line(),
                place.column()
            ),
            Self::AnotherForm(place) => write!(
                formatter,
                "The answer of the server is JSON of another form than a work or none: see line {}, column {}.",
                place.line(),
                place.column()
            ),
            Self::AnotherValue(field) => write!(
                formatter,
                "The server gave a work that cannot be read: its {field}."
            ),
        }
    }
}

#[derive(Debug)]
pub struct Work {
    pub id: Identifier,
    pub held_for_seconds: u64,
    pub asks: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    AgentNotStarted,
    AgentFailed,
    HoldTooShort,
    OutcomeUnknown,
}

#[derive(Clone, Copy, Debug)]
pub enum End {
    Completed,
    Failed,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "step", rename_all = "kebab-case")]
pub enum SessionStep {
    PullRequestOpened { address: PullRequest },
    SessionEnded,
    WorkCompleted,
    WorkFailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    SessionStarted,
    StartFailed(Reason),
    OfTheSession(SessionStep),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reception {
    Taken,
    NotOfThisComputer,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct GivenWork {
    id: String,
    kind: String,
    #[serde(rename = "heldForSeconds")]
    held_for_seconds: u64,
    asks: String,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Answer {
    #[serde(deserialize_with = "Option::deserialize")]
    work: Option<GivenWork>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

impl Reason {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::AgentNotStarted => "agent-not-started",
            Self::AgentFailed => "agent-failed",
            Self::HoldTooShort => "hold-too-short",
            Self::OutcomeUnknown => "outcome-unknown",
        }
    }
}

impl SessionStep {
    #[must_use]
    pub const fn end(&self) -> Option<End> {
        match self {
            Self::PullRequestOpened { .. } | Self::SessionEnded => None,
            Self::WorkCompleted => Some(End::Completed),
            Self::WorkFailed => Some(End::Failed),
        }
    }

    fn body(&self) -> String {
        match self {
            Self::PullRequestOpened { address } => format!(
                r#"{{"step":"pull-request-opened","address":"{}"}}"#,
                address.text()
            ),
            Self::SessionEnded => r#"{"step":"session-ended"}"#.to_owned(),
            Self::WorkCompleted => r#"{"step":"work-completed"}"#.to_owned(),
            Self::WorkFailed => r#"{"step":"work-failed"}"#.to_owned(),
        }
    }
}

impl Step {
    fn body(&self) -> String {
        match self {
            Self::SessionStarted => r#"{"step":"session-started"}"#.to_owned(),
            Self::StartFailed(reason) => {
                format!(r#"{{"step":"start-failed","reason":"{}"}}"#, reason.word())
            }
            Self::OfTheSession(step) => step.body(),
        }
    }
}

fn failure_of_a_body(cause: ureq::Error) -> Failure {
    if matches!(cause, ureq::Error::BodyExceedsLimit(_)) {
        Failure::TooLarge
    } else {
        Failure::NoAnswer(cause)
    }
}

fn failure_of_a_form(cause: serde_json::Error) -> Failure {
    if cause.is_data() {
        Failure::AnotherForm(cause)
    } else {
        Failure::NoJson(cause)
    }
}

fn work_in(given: GivenWork) -> Result<Work, Failure> {
    let id = Identifier::of(&given.id).ok_or(Failure::AnotherValue(Field::Id))?;
    if given.kind != KIND {
        return Err(Failure::AnotherValue(Field::Kind));
    }
    if given.asks.is_empty() {
        return Err(Failure::AnotherValue(Field::Asks));
    }
    Ok(Work {
        id,
        held_for_seconds: given.held_for_seconds,
        asks: given.asks,
    })
}

fn body_of(mut answer: Response<Body>) -> Result<Vec<u8>, Failure> {
    answer
        .body_mut()
        .with_config()
        .limit(MOST_BYTES_OF_AN_ANSWER)
        .read_to_vec()
        .map_err(failure_of_a_body)
}

fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(LONGEST_WAIT))
        .max_redirects(0)
        .proxy(None)
        .http_status_as_error(false)
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent()
}

fn seconds_in(retry_after: &HeaderValue) -> Option<u64> {
    let Ok(text) = retry_after.to_str() else {
        return None;
    };
    let is_a_number = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    is_a_number.then(|| text.parse().unwrap_or(u64::MAX))
}

pub struct Server {
    agent: Agent,
    address: Address,
    key: Key,
    pause_named_last: Option<u64>,
}

impl Server {
    #[must_use]
    pub fn at(address: Address, key: Key) -> Self {
        Self {
            agent: agent(),
            address,
            key,
            pause_named_last: None,
        }
    }

    #[must_use]
    pub const fn seconds_of_the_pause_named_last(&self) -> Option<u64> {
        self.pause_named_last
    }

    fn answer_to(&mut self, path: &str, body: &str) -> Result<Response<Body>, Failure> {
        let answer = self
            .agent
            .post(self.address.followed_by(path))
            .header("Authorization", format!("Bearer {}", self.key.text()))
            .content_type("application/json")
            .send(body)
            .map_err(Failure::NoAnswer)?;
        self.pause_named_last = answer.headers().get(RETRY_AFTER).and_then(seconds_in);
        Ok(answer)
    }

    pub fn next_work(&mut self) -> Result<Option<Work>, Failure> {
        let answer = self.answer_to("/holds", QUESTION)?;
        if answer.status() != StatusCode::OK {
            return Err(Failure::AnotherStatus(answer.status()));
        }
        let answer: Answer =
            serde_json::from_slice(&body_of(answer)?).map_err(failure_of_a_form)?;
        answer.work.map(work_in).transpose()
    }

    pub fn tell(&mut self, step: &Step, id: &Identifier) -> Result<Reception, Failure> {
        let status = self
            .answer_to(&format!("/works/{}/steps", id.text()), &step.body())?
            .status();
        if status.is_success() {
            Ok(Reception::Taken)
        } else if [StatusCode::NOT_FOUND, StatusCode::CONFLICT].contains(&status) {
            Ok(Reception::NotOfThisComputer)
        } else {
            Err(Failure::AnotherStatus(status))
        }
    }

    pub fn send_a_heartbeat_of(&mut self, id: &Identifier) -> Result<(), Failure> {
        self.answer_to(&format!("/works/{}/heartbeats", id.text()), "{}")
            .map(drop)
    }
}
