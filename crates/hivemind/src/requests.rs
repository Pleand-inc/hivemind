use std::fmt;
use std::time::Duration;

use http::header::{AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER};
use http::{HeaderValue, Response, StatusCode};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, AsSendBody, Body};

use crate::address::Address;
use crate::decision::Decision;
use crate::identifier::Identifier;
use crate::key::Key;
use crate::pull_request::PullRequest;
use crate::time_of_a_session::TimeOfASession;

pub const LONGEST_WAIT: Duration = Duration::from_secs(10);
pub const LONGEST_WAIT_OF_A_HOOK: Duration = Duration::from_secs(5);
const MOST_BYTES_OF_AN_ANSWER: u64 = 1_000_000;
const KIND: &str = "session";
const ASKS_FOR_A_WORK: &str = r#"{"kinds":["session"]}"#;
const JSON: &str = "application/json";
const MERGE_PATCH: &str = "application/merge-patch+json";

pub enum Method {
    Get,
    Post(String),
    Put(String),
    Patch(String),
    Delete,
}

pub struct Request {
    pub method: Method,
    pub path: String,
}

#[derive(Clone, Copy, Debug)]
pub enum Field {
    Id,
    Kind,
    Asks,
}

#[derive(Debug)]
pub enum Failure {
    NotPutIntoJson(serde_json::Error),
    NoAnswerWithin(Duration),
    NoAnswer(ureq::Error),
    AnotherStatus(StatusCode),
    NoRecordKept,
    TooLarge(u64),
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
            Self::NotPutIntoJson(cause) => {
                write!(formatter, "The request could not be put into JSON: {cause}")
            }
            Self::NoAnswerWithin(longest) => write!(
                formatter,
                "The server gave no answer within {} seconds.",
                longest.as_secs()
            ),
            Self::NoAnswer(cause) => write!(formatter, "The server gave no answer: {cause}"),
            Self::AnotherStatus(status) => write!(
                formatter,
                "The server answered with the status {}.",
                status.as_u16()
            ),
            Self::NoRecordKept => formatter.write_str("The server keeps no record of works."),
            Self::TooLarge(most) => write!(
                formatter,
                "The answer of the server is larger than {most} bytes."
            ),
            Self::NoJson(place) => write!(
                formatter,
                "The answer of the server is no JSON: it breaks off or goes wrong at line {}, column {}.",
                place.line(),
                place.column()
            ),
            Self::AnotherForm(place) => write!(
                formatter,
                "The answer of the server is JSON of another form than hivemind asked for: see line {}, column {}.",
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

impl Failure {
    #[must_use]
    pub fn after_the_wait_of_a_hook(self) -> Self {
        if matches!(self, Self::NoAnswerWithin(_)) {
            Self::NoAnswerWithin(LONGEST_WAIT_OF_A_HOOK)
        } else {
            self
        }
    }
}

#[derive(Debug)]
pub struct Work {
    pub id: Identifier,
    pub held_for_seconds: u64,
    pub asks: String,
    pub time: TimeOfASession,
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

#[derive(Clone, Debug)]
pub struct QuestionOfAWork {
    pub work: Identifier,
    pub question: Identifier,
}

#[derive(Clone, Debug, Serialize)]
pub struct Asked {
    pub tool: String,
    pub input: String,
    pub cut: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceptionOfAQuestion {
    Taken,
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerToAQuestion {
    Given(Decision),
    NotYet,
    QuestionEnded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceptionOfALeaving {
    Taken,
    NoLeavingsKnown,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StateOfASession {
    Working,
    Asking,
    Idle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Lives(Option<StateOfASession>),
    Gone,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct AnswerOnTheWeb {
    #[serde(deserialize_with = "Option::deserialize")]
    answer: Option<String>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct GivenWork {
    id: String,
    kind: String,
    #[serde(rename = "heldForSeconds")]
    held_for_seconds: u64,
    asks: String,
    #[serde(default, rename = "endsAfterSeconds")]
    time: TimeOfASession,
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

impl Sign {
    const fn body(self) -> &'static str {
        match self {
            Self::Lives(Some(StateOfASession::Working)) => r#"{"state":"working"}"#,
            Self::Lives(Some(StateOfASession::Asking)) => r#"{"state":"asking"}"#,
            Self::Lives(Some(StateOfASession::Idle)) => r#"{"state":"idle"}"#,
            Self::Lives(None) => r#"{"state":"unknown"}"#,
            Self::Gone => r#"{"state":"gone"}"#,
        }
    }
}

impl QuestionOfAWork {
    fn path(&self) -> String {
        format!(
            "/works/{}/questions/{}",
            self.work.text(),
            self.question.text()
        )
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

fn failure_of_an_answer(cause: ureq::Error, longest: Duration) -> Failure {
    if let ureq::Error::BodyExceedsLimit(most) = cause {
        Failure::TooLarge(most)
    } else if matches!(cause, ureq::Error::Timeout(_)) {
        Failure::NoAnswerWithin(longest)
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
        time: given.time,
    })
}

fn first_of_the_body(answer: &mut Response<Body>, most: u64) -> Result<Vec<u8>, ureq::Error> {
    answer.body_mut().with_config().limit(most).read_to_vec()
}

fn body_of(mut answer: Response<Body>, longest: Duration) -> Result<Vec<u8>, Failure> {
    first_of_the_body(&mut answer, MOST_BYTES_OF_AN_ANSWER)
        .map_err(|cause| failure_of_an_answer(cause, longest))
}

pub struct WholeAnswer {
    pub status: StatusCode,
    body: Vec<u8>,
}

impl WholeAnswer {
    fn of(answer: Response<Body>, longest: Duration) -> Result<Self, Failure> {
        let status = answer.status();
        body_of(answer, longest).map(|body| Self { status, body })
    }

    pub fn read<T: DeserializeOwned>(&self) -> Result<T, Failure> {
        serde_json::from_slice(&self.body).map_err(failure_of_a_form)
    }
}

fn reception_by(status: StatusCode) -> Result<ReceptionOfAQuestion, Failure> {
    let refusals = [
        StatusCode::BAD_REQUEST,
        StatusCode::NOT_FOUND,
        StatusCode::CONFLICT,
    ];
    if status.is_success() {
        Ok(ReceptionOfAQuestion::Taken)
    } else if refusals.contains(&status) {
        Ok(ReceptionOfAQuestion::Refused)
    } else {
        Err(Failure::AnotherStatus(status))
    }
}

const fn body_of_an_end(handed_over: Option<Decision>) -> &'static str {
    match handed_over {
        Some(Decision::Allow) => r#"{"state":"ended","answer":"allow"}"#,
        Some(Decision::Deny) => r#"{"state":"ended","answer":"deny"}"#,
        None => r#"{"state":"ended","answer":null}"#,
    }
}

fn agent() -> Agent {
    Agent::config_builder()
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

#[must_use]
pub fn seconds_in(retry_after: &HeaderValue) -> Option<u64> {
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

    fn header_with_the_key(&self) -> String {
        format!("Bearer {}", self.key.text())
    }

    fn arrived(
        &mut self,
        answer: Result<Response<Body>, ureq::Error>,
        longest: Duration,
    ) -> Result<Response<Body>, Failure> {
        let answer = answer.map_err(|cause| failure_of_an_answer(cause, longest))?;
        self.pause_named_last = answer.headers().get(RETRY_AFTER).and_then(seconds_in);
        Ok(answer)
    }

    fn sent(
        &self,
        request: http::Result<http::Request<impl AsSendBody>>,
        longest: Duration,
    ) -> Result<Response<Body>, ureq::Error> {
        let request = self
            .agent
            .configure_request(request?)
            .timeout_global(Some(longest))
            .build();
        self.agent.run(request)
    }

    fn answer_to(
        &mut self,
        request: Request,
        longest: Duration,
    ) -> Result<Response<Body>, Failure> {
        let head = |method| {
            http::Request::builder()
                .method(method)
                .uri(self.address.followed_by(&request.path))
                .header(AUTHORIZATION, self.header_with_the_key())
        };
        let with_a_body = |method, kind, body: String| {
            self.sent(head(method).header(CONTENT_TYPE, kind).body(body), longest)
        };
        let answer = match request.method {
            Method::Get => self.sent(head(http::Method::GET).body(()), longest),
            Method::Delete => self.sent(head(http::Method::DELETE).body(()), longest),
            Method::Post(body) => with_a_body(http::Method::POST, JSON, body),
            Method::Put(body) => with_a_body(http::Method::PUT, JSON, body),
            Method::Patch(body) => with_a_body(http::Method::PATCH, MERGE_PATCH, body),
        };
        self.arrived(answer, longest)
    }

    pub fn whole_answer_to(
        &mut self,
        request: Request,
        longest: Duration,
    ) -> Result<WholeAnswer, Failure> {
        self.answer_to(request, longest)
            .and_then(|answer| WholeAnswer::of(answer, longest))
    }

    pub fn answer_of_at_most(
        &mut self,
        most: u64,
        request: Request,
    ) -> Result<WholeAnswer, Failure> {
        let mut answer = self.answer_to(request, LONGEST_WAIT)?;
        let body = first_of_the_body(&mut answer, most)
            .map_err(|cause| failure_of_an_answer(cause, LONGEST_WAIT))?;
        Ok(WholeAnswer {
            status: answer.status(),
            body,
        })
    }

    pub fn next_work(&mut self) -> Result<Option<Work>, Failure> {
        let request = Request {
            method: Method::Post(ASKS_FOR_A_WORK.to_owned()),
            path: "/holds".to_owned(),
        };
        let answer = self.answer_to(request, LONGEST_WAIT)?;
        if answer.status() != StatusCode::OK {
            return Err(Failure::AnotherStatus(answer.status()));
        }
        let answer: Answer =
            serde_json::from_slice(&body_of(answer, LONGEST_WAIT)?).map_err(failure_of_a_form)?;
        answer.work.map(work_in).transpose()
    }

    pub fn tell(&mut self, step: &Step, id: &Identifier) -> Result<Reception, Failure> {
        let request = Request {
            method: Method::Post(step.body()),
            path: format!("/works/{}/steps", id.text()),
        };
        let status = self.answer_to(request, LONGEST_WAIT)?.status();
        if status.is_success() {
            Ok(Reception::Taken)
        } else if [StatusCode::NOT_FOUND, StatusCode::CONFLICT].contains(&status) {
            Ok(Reception::NotOfThisComputer)
        } else {
            Err(Failure::AnotherStatus(status))
        }
    }

    pub fn send_a_heartbeat_of(&mut self, id: &Identifier) -> Result<(), Failure> {
        let request = Request {
            method: Method::Post("{}".to_owned()),
            path: format!("/works/{}/heartbeats", id.text()),
        };
        self.answer_to(request, LONGEST_WAIT).map(drop)
    }

    pub fn tell_the_leaving_of(
        &mut self,
        session: &Identifier,
        time_left: Duration,
    ) -> Result<ReceptionOfALeaving, Failure> {
        if time_left.is_zero() {
            return Err(Failure::NoAnswerWithin(LONGEST_WAIT_OF_A_HOOK));
        }
        let request = Request {
            method: Method::Patch(r#"{"state":"left"}"#.to_owned()),
            path: format!("/sessions/{}", session.text()),
        };
        let status = self
            .whole_answer_to(request, time_left)
            .map_err(Failure::after_the_wait_of_a_hook)?
            .status;
        if status.is_success() {
            Ok(ReceptionOfALeaving::Taken)
        } else if status == StatusCode::NOT_FOUND {
            Ok(ReceptionOfALeaving::NoLeavingsKnown)
        } else {
            Err(Failure::AnotherStatus(status))
        }
    }

    pub fn tell_how_a_session_is(
        &mut self,
        session: &Identifier,
        sign: Sign,
    ) -> Result<(), Failure> {
        let request = Request {
            method: Method::Patch(sign.body().to_owned()),
            path: format!("/sessions/{}", session.text()),
        };
        let status = self.answer_to(request, LONGEST_WAIT)?.status();
        if status.is_success() {
            Ok(())
        } else {
            Err(Failure::AnotherStatus(status))
        }
    }

    pub fn tell_a_question(
        &mut self,
        id: &QuestionOfAWork,
        asked: Option<Asked>,
    ) -> Result<ReceptionOfAQuestion, Failure> {
        let body = asked
            .map_or_else(
                || Ok("{}".to_owned()),
                |asked| serde_json::to_string(&asked),
            )
            .map_err(Failure::NotPutIntoJson)?;
        let request = Request {
            method: Method::Put(body),
            path: id.path(),
        };
        self.answer_to(request, LONGEST_WAIT)
            .and_then(|answer| reception_by(answer.status()))
    }

    pub fn tell_the_end_of_a_question(
        &mut self,
        id: &QuestionOfAWork,
        handed_over: Option<Decision>,
    ) -> Result<(), Failure> {
        let request = Request {
            method: Method::Patch(body_of_an_end(handed_over).to_owned()),
            path: id.path(),
        };
        self.answer_to(request, LONGEST_WAIT)
            .and_then(|answer| reception_by(answer.status()))
            .map(drop)
    }

    pub fn answer_to_a_question(
        &mut self,
        id: &QuestionOfAWork,
    ) -> Result<AnswerToAQuestion, Failure> {
        let request = Request {
            method: Method::Get,
            path: id.path(),
        };
        let answer = self.answer_to(request, LONGEST_WAIT)?;
        match answer.status() {
            StatusCode::OK => {
                let given: AnswerOnTheWeb = serde_json::from_slice(&body_of(answer, LONGEST_WAIT)?)
                    .map_err(failure_of_a_form)?;
                Ok(given
                    .answer
                    .and_then(|text| Decision::in_the_text(&text))
                    .map_or(AnswerToAQuestion::NotYet, AnswerToAQuestion::Given))
            }
            StatusCode::NOT_FOUND | StatusCode::CONFLICT => Ok(AnswerToAQuestion::QuestionEnded),
            status => Err(Failure::AnotherStatus(status)),
        }
    }
}
