use std::fmt;
use std::time::Duration;

use http::StatusCode;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::field::Field;
use crate::identifier::Identifier;
use crate::name_of_a_work::{NameInTheRecord, NameOfAWork, is_written_as_a_name};
use crate::requests::{self, Server, WholeAnswer};
use crate::session_of_a_command::Session;

const MOST_CHARACTERS_OF_A_REASON: usize = 50;

#[derive(Debug)]
pub enum Failure {
    NotPutIntoJson(serde_json::Error),
    Request(requests::Failure),
    OfAnotherCommand,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotPutIntoJson(cause) => {
                write!(formatter, "The request could not be put into JSON: {cause}")
            }
            Self::Request(cause) => cause.fmt(formatter),
            Self::OfAnotherCommand => formatter.write_str(
                "The server answered with a work, but its name, its state, its session, its organisation, its request or a part of the request is not the one that this command leads to.",
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Start,
    Open,
    Claim,
    Request,
    Tick,
    Untick,
    Note,
    Release,
    Complete,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Place {
    WithoutAnOrganisation,
    Of(String),
    #[default]
    #[serde(skip)]
    NotSaid,
}

#[derive(Clone, Debug, Serialize)]
pub struct NotedBranch {
    pub repository: String,
    pub name: String,
    #[serde(rename = "pullRequest", skip_serializing_if = "Option::is_none")]
    pub pull_request: Option<u32>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Given {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<String>,
    #[serde(rename = "part", skip_serializing_if = "Option::is_none")]
    pub number_of_a_part: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waits: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<NotedBranch>,
    #[serde(rename = "organisation", skip_serializing_if = "Place::is_not_said")]
    pub place: Place,
}

#[derive(Debug)]
pub struct Command {
    pub act: Act,
    pub name: NameOfAWork,
    pub session: Session,
    pub given: Given,
}

#[derive(Serialize)]
struct Body {
    session: String,
    #[serde(flatten)]
    given: Given,
}

#[derive(Serialize)]
struct Following {
    earlier: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct Branch {
    pub repository: String,
    pub name: String,
    #[serde(rename = "pullRequest")]
    pub pull_request: Option<u64>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct Part {
    pub text: String,
    pub done: bool,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct Work {
    pub name: NameInTheRecord,
    #[serde(default, rename = "organisation")]
    pub place: Place,
    pub request: Option<String>,
    #[serde(default)]
    pub parts: Vec<Part>,
    pub what: Option<String>,
    pub progress: Option<String>,
    pub waits: Option<String>,
    pub next: Option<String>,
    #[serde(default)]
    pub branches: Vec<Branch>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct Holder {
    pub session: String,
    pub computer: Option<String>,
    pub state: Option<String>,
    #[serde(rename = "workedAt")]
    pub worked_at: Option<String>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct WorkOfAnotherSession {
    pub holder: Holder,
    #[serde(flatten)]
    pub work: Work,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct WorkOfNoSession {
    #[serde(rename = "wasYours")]
    was_yours: Option<bool>,
    #[serde(flatten)]
    pub work: Work,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct Works {
    pub yours: Vec<Work>,
    pub others: Vec<WorkOfAnotherSession>,
    pub free: Vec<WorkOfNoSession>,
    #[serde(rename = "notRead")]
    pub not_read: Option<Vec<Place>>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Debug)]
pub enum Refusal {
    Exists(Option<Holder>),
    HeldByAnotherSession(Option<Holder>),
    NameNotSaid,
    NotTheHolder(Option<Holder>),
    HeldByNoSession,
    Done,
    Missing,
    RequestNotTaken,
    NoSuchPart,
    BranchOfAnotherWork(Option<String>),
    HandedOver,
    UnknownOrganisation,
    AmbiguousOrganisation(Vec<Place>),
    HeldInSeveralPlaces(Vec<Place>),
    SessionOfAnotherComputer,
    ForAnotherReason(String),
}

#[derive(Debug)]
pub enum Answer {
    Done(Work),
    Refused(Refusal),
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct WorkAfterACommand {
    state: String,
    #[serde(deserialize_with = "Option::deserialize")]
    session: Option<String>,
    #[serde(flatten)]
    work: Work,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct AnswerWithAWork {
    work: WorkAfterACommand,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct AnswerWithARefusal {
    refused: String,
    #[serde(default)]
    holder: Field<Holder>,
    #[serde(default)]
    work: Field<String>,
    #[serde(default)]
    organisations: Field<Vec<Place>>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

impl Place {
    const fn is_not_said(&self) -> bool {
        matches!(self, Self::NotSaid)
    }

    fn is_answered_with(&self, answered: &Self) -> bool {
        match self {
            Self::NotSaid => true,
            Self::WithoutAnOrganisation => !matches!(answered, Self::Of(_)),
            Self::Of(_) => self == answered,
        }
    }
}

impl Given {
    #[must_use]
    pub fn has_its_request_in(&self, work: &Work) -> bool {
        let texts = work.parts.iter().map(|part| &part.text);
        (self.request.is_none() || self.request == work.request)
            && (self.parts.is_empty() || self.parts.iter().eq(texts))
    }
}

impl Work {
    pub fn numbered_parts(&self) -> impl Iterator<Item = (u32, &Part)> {
        (1..).zip(&self.parts)
    }

    #[must_use]
    pub fn with_each_long_text(&self, changed: impl Fn(&str) -> String) -> Self {
        let changed_if_given = |text: &Option<String>| text.as_deref().map(&changed);
        let parts = self.parts.iter().map(|part| Part {
            text: changed(&part.text),
            ..part.clone()
        });
        Self {
            request: changed_if_given(&self.request),
            parts: parts.collect(),
            what: changed_if_given(&self.what),
            progress: changed_if_given(&self.progress),
            waits: changed_if_given(&self.waits),
            next: changed_if_given(&self.next),
            ..self.clone()
        }
    }

    fn has_a_part_that_is(&self, done: bool, number: Option<u32>) -> bool {
        self.numbered_parts()
            .any(|(place, part)| Some(place) == number && part.done == done)
    }
}

impl Works {
    #[must_use]
    pub fn are_those_of_each_place(&self) -> bool {
        self.not_read.as_ref().is_none_or(Vec::is_empty)
    }
}

impl WorkOfNoSession {
    #[must_use]
    pub fn was_let_go_of(&self) -> bool {
        self.was_yours == Some(true)
    }
}

impl Act {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Open => "open",
            Self::Claim => "claim",
            Self::Request => "request",
            Self::Tick => "tick",
            Self::Untick => "untick",
            Self::Note => "note",
            Self::Release => "release",
            Self::Complete => "complete",
        }
    }

    const fn state_after_it(self) -> &'static str {
        match self {
            Self::Start | Self::Claim | Self::Request | Self::Tick | Self::Untick | Self::Note => {
                "held"
            }
            Self::Open | Self::Release => "open",
            Self::Complete => "done",
        }
    }

    const fn leaves_the_session_on_the_work(self) -> bool {
        match self {
            Self::Start
            | Self::Claim
            | Self::Request
            | Self::Tick
            | Self::Untick
            | Self::Note
            | Self::Complete => true,
            Self::Open | Self::Release => false,
        }
    }
}

fn is_a_word_of_a_refusal(word: &str) -> bool {
    word.len() <= MOST_CHARACTERS_OF_A_REASON && is_written_as_a_name(word)
}

impl AnswerWithARefusal {
    fn refusal(self) -> Option<Refusal> {
        match self.refused.as_str() {
            "exists" => Some(Refusal::Exists(self.holder.read())),
            "held" => Some(Refusal::HeldByAnotherSession(self.holder.read())),
            "no-words" | "name-not-said" => Some(Refusal::NameNotSaid),
            "not-holder" => Some(Refusal::NotTheHolder(self.holder.read())),
            "not-held" => Some(Refusal::HeldByNoSession),
            "done" => Some(Refusal::Done),
            "missing" => Some(Refusal::Missing),
            "bad-request" => Some(Refusal::RequestNotTaken),
            "no-part" => Some(Refusal::NoSuchPart),
            "branch-taken" => Some(Refusal::BranchOfAnotherWork(self.work.read())),
            "handed-over" => Some(Refusal::HandedOver),
            "unknown-organisation" => Some(Refusal::UnknownOrganisation),
            "ambiguous-organisation" => Some(Refusal::AmbiguousOrganisation(
                self.organisations.read().unwrap_or_default(),
            )),
            "held-twice" => Some(Refusal::HeldInSeveralPlaces(
                self.organisations.read().unwrap_or_default(),
            )),
            "session-of-another-computer" => Some(Refusal::SessionOfAnotherComputer),
            word => {
                is_a_word_of_a_refusal(word).then(|| Refusal::ForAnotherReason(word.to_owned()))
            }
        }
    }
}

impl Command {
    fn has_written_into(&self, work: &Work) -> bool {
        match self.act {
            Act::Request => self.given.has_its_request_in(work),
            Act::Tick => work.has_a_part_that_is(true, self.given.number_of_a_part),
            Act::Untick => work.has_a_part_that_is(false, self.given.number_of_a_part),
            Act::Start | Act::Open | Act::Claim | Act::Note | Act::Release | Act::Complete => true,
        }
    }

    fn is_done_in(&self, answered: &WorkAfterACommand) -> bool {
        let session = self
            .act
            .leaves_the_session_on_the_work()
            .then(|| self.session.at_the_server().text());
        answered.work.name.text() == self.name.text()
            && answered.state == self.act.state_after_it()
            && answered.session.as_deref() == session
            && self.given.place.is_answered_with(&answered.work.place)
            && self.has_written_into(&answered.work)
    }

    fn read(&self, answer: &WholeAnswer) -> Result<Answer, Failure> {
        match answer.status {
            StatusCode::OK => {
                let answered: AnswerWithAWork = answer.read().map_err(Failure::Request)?;
                if self.is_done_in(&answered.work) {
                    Ok(Answer::Done(answered.work.work))
                } else {
                    Err(Failure::OfAnotherCommand)
                }
            }
            StatusCode::CONFLICT => answer
                .read::<AnswerWithARefusal>()
                .map_err(Failure::Request)?
                .refusal()
                .map(Answer::Refused)
                .ok_or(Failure::Request(requests::Failure::AnotherStatus(
                    answer.status,
                ))),
            status => Err(Failure::Request(requests::Failure::AnotherStatus(status))),
        }
    }

    pub fn send_to(&self, server: &mut Server) -> Result<Answer, Failure> {
        let body = Body {
            session: self.session.at_the_server().text().to_owned(),
            given: self.given.clone(),
        };
        let body = serde_json::to_string(&body).map_err(Failure::NotPutIntoJson)?;
        let path = format!("/works/{}/{}", self.name.text(), self.act.word());
        let answer = server
            .whole_answer_to(&path, &body)
            .map_err(Failure::Request)?;
        self.read(&answer)
    }
}

fn works_in(answer: &WholeAnswer) -> Result<Works, requests::Failure> {
    if answer.status == StatusCode::OK {
        answer.read()
    } else {
        Err(requests::Failure::AnotherStatus(answer.status))
    }
}

pub fn works_told_after_a_following(
    later: &Identifier,
    earlier: &[&Identifier],
    server: &mut Server,
) -> Result<Works, requests::Failure> {
    let following = Following {
        earlier: earlier
            .iter()
            .map(|session| session.text().to_owned())
            .collect(),
    };
    let body = serde_json::to_string(&following).map_err(requests::Failure::NotPutIntoJson)?;
    let path = format!("/sessions/{}/follow", later.text());
    works_in(&server.whole_answer_to_a_hook(&path, &body)?)
}

pub fn works_told_to(
    session: Option<&Identifier>,
    server: &mut Server,
    longest: Duration,
) -> Result<Works, requests::Failure> {
    let query = session.map_or_else(String::new, |session| {
        format!("?session={}", session.text())
    });
    works_in(&server.whole_answer_at(&format!("/works{query}"), longest)?)
}
