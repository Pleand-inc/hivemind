use std::fmt;
use std::time::Duration;

use http::StatusCode;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::field::Field;
use crate::identifier::Identifier;
use crate::name_of_a_work::{NameInTheRecord, NameOfAWork, is_written_as_a_name};
use crate::requests::{
    self, LONGEST_WAIT, LONGEST_WAIT_OF_A_HOOK, Method, Request, Server, WholeAnswer,
};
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
                "The server answered with a work, but its name, its state, its session, its organization, its person, its request or a part of the request is not the one that this command leads to.",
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

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum Place {
    WithoutAnOrganization,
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
    #[serde(rename = "for", skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    #[serde(skip)]
    pub number_of_a_part: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waits: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    #[serde(skip)]
    pub branch: Option<NotedBranch>,
    #[serde(skip)]
    pub place: Place,
}

#[derive(Clone, Debug)]
pub struct Command {
    pub act: Act,
    pub name: NameOfAWork,
    pub session: Session,
    pub given: Given,
}

#[derive(Serialize)]
struct Body {
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    done: Option<bool>,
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
    #[serde(default, rename = "organization")]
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
pub struct SessionOfAPerson {
    pub session: String,
    pub person: Option<String>,
    pub computer: Option<String>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct Holder {
    pub state: Option<String>,
    #[serde(rename = "workedAt")]
    pub worked_at: Option<String>,
    #[serde(flatten)]
    pub who: SessionOfAPerson,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct ListedWork {
    pub opener: Option<SessionOfAPerson>,
    #[serde(rename = "for")]
    pub person: Option<String>,
    #[serde(rename = "forYou")]
    for_you: Option<bool>,
    #[serde(rename = "youOpened")]
    you_opened: Option<bool>,
    #[serde(flatten)]
    pub work: Work,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct WorkOfAnotherSession {
    pub holder: Holder,
    #[serde(flatten)]
    pub listed: ListedWork,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct WorkOfNoSession {
    #[serde(rename = "wasYours")]
    was_yours: Option<bool>,
    #[serde(flatten)]
    pub listed: ListedWork,
}

#[derive(Debug, Deserialize)]
#[serde(expecting = "an object")]
pub struct Works {
    pub yours: Vec<ListedWork>,
    pub others: Vec<WorkOfAnotherSession>,
    pub free: Vec<WorkOfNoSession>,
    pub done: Option<Vec<ListedWork>>,
    #[serde(rename = "notRead")]
    pub not_read: Option<Vec<Place>>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Debug)]
pub enum Refusal {
    Exists(Option<Box<Holder>>),
    HeldByAnotherSession(Option<Box<Holder>>),
    NameNotSaid,
    NotTheHolder(Option<Box<Holder>>),
    HeldByNoSession,
    Done,
    Missing,
    RequestNotTaken,
    NoSuchPart,
    BranchOfAnotherWork(Option<String>),
    HandedOver,
    UnknownOrganization,
    AmbiguousOrganization(Vec<Place>),
    HeldInSeveralPlaces(Vec<Place>),
    SessionOfAnotherComputer,
    UnknownPerson,
    AmbiguousPerson(Vec<String>),
    ForAnotherReason(String),
}

#[derive(Debug)]
pub enum Answer {
    Done {
        work: Box<Work>,
        person: Option<String>,
    },
    NotHeldByTheSession,
    Refused(Refusal),
}

#[derive(Clone, Copy, Debug)]
pub enum FirstPart {
    TheBranch,
    WhatComesNext,
}

#[derive(Debug)]
pub struct Outcome {
    pub written_before: Option<FirstPart>,
    pub answer: Result<Answer, Failure>,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct WorkAfterACommand {
    state: String,
    #[serde(deserialize_with = "Option::deserialize")]
    session: Option<String>,
    #[serde(default, rename = "for")]
    person: Field<String>,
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
struct Reason {
    code: String,
    #[serde(default)]
    holder: Field<Box<Holder>>,
    #[serde(default)]
    work: Field<String>,
    #[serde(default)]
    organizations: Field<Vec<Place>>,
    #[serde(default)]
    persons: Field<Vec<String>>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct AnswerWithARefusal {
    error: Reason,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[must_use]
pub fn percent_encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

impl Place {
    fn in_a_query(&self) -> Option<String> {
        match self {
            Self::NotSaid => None,
            Self::WithoutAnOrganization => Some("organization=".to_owned()),
            Self::Of(organization) => {
                Some(format!("organization={}", percent_encoded(organization)))
            }
        }
    }

    #[must_use]
    pub fn is_answered_with(&self, answered: &Self) -> bool {
        match self {
            Self::NotSaid => true,
            Self::WithoutAnOrganization => !matches!(answered, Self::Of(_)),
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

impl ListedWork {
    #[must_use]
    pub fn is_for_the_person_of_the_computer(&self) -> bool {
        self.for_you == Some(true)
    }

    #[must_use]
    pub fn was_opened_by_the_session(&self) -> bool {
        self.you_opened == Some(true)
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
            Self::Open => "add",
            Self::Claim => "claim",
            Self::Request => "request",
            Self::Tick => "tick",
            Self::Untick => "untick",
            Self::Note => "note",
            Self::Release => "release",
            Self::Complete => "complete",
        }
    }

    const fn state_that_it_asks_for(self) -> Option<&'static str> {
        match self {
            Self::Start => Some("held"),
            Self::Open => Some("open"),
            Self::Complete => Some("done"),
            Self::Claim
            | Self::Request
            | Self::Tick
            | Self::Untick
            | Self::Note
            | Self::Release => None,
        }
    }

    const fn mark_that_it_writes(self) -> Option<bool> {
        match self {
            Self::Tick => Some(true),
            Self::Untick => Some(false),
            Self::Start
            | Self::Open
            | Self::Claim
            | Self::Request
            | Self::Note
            | Self::Release
            | Self::Complete => None,
        }
    }
}

fn is_a_word_of_a_refusal(word: &str) -> bool {
    word.len() <= MOST_CHARACTERS_OF_A_REASON && is_written_as_a_name(word)
}

impl Reason {
    fn refusal(self) -> Option<Refusal> {
        match self.code.as_str() {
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
            "unknown-organization" => Some(Refusal::UnknownOrganization),
            "ambiguous-organization" => Some(Refusal::AmbiguousOrganization(
                self.organizations.read().unwrap_or_default(),
            )),
            "held-twice" => Some(Refusal::HeldInSeveralPlaces(
                self.organizations.read().unwrap_or_default(),
            )),
            "session-of-another-computer" => Some(Refusal::SessionOfAnotherComputer),
            "unknown-person" => Some(Refusal::UnknownPerson),
            "ambiguous-person" => Some(Refusal::AmbiguousPerson(
                self.persons.read().unwrap_or_default(),
            )),
            word => {
                is_a_word_of_a_refusal(word).then(|| Refusal::ForAnotherReason(word.to_owned()))
            }
        }
    }
}

impl Command {
    fn has_written_into(&self, work: &Work) -> bool {
        let has_the_mark = self
            .act
            .mark_that_it_writes()
            .is_none_or(|done| work.has_a_part_that_is(done, self.given.number_of_a_part));
        has_the_mark && (self.act != Act::Request || self.given.has_its_request_in(work))
    }

    fn is_done_in(&self, answered: &WorkAfterACommand) -> bool {
        let session = (self.act != Act::Open).then(|| self.session.at_the_server().text());
        answered.work.name.text() == self.name.text()
            && answered.state == self.act.state_that_it_asks_for().unwrap_or("held")
            && answered.session.as_deref() == session
            && self.given.place.is_answered_with(&answered.work.place)
            && self.has_written_into(&answered.work)
    }

    fn person_named_with(&self, answered: Field<String>) -> Option<String> {
        self.given
            .person
            .as_ref()
            .and_then(|_| answered.read())
            .filter(|person| !person.is_empty())
    }

    fn path(&self) -> String {
        let session = self.session.at_the_server().text();
        let asks = Some(format!("session={session}"));
        let (below_the_work, asks) = match self.act {
            Act::Claim | Act::Release => (format!("/holders/{session}"), None),
            Act::Note if self.given.branch.is_some() => ("/branches".to_owned(), asks),
            Act::Tick
            | Act::Untick
            | Act::Start
            | Act::Open
            | Act::Request
            | Act::Note
            | Act::Complete => (
                self.given
                    .number_of_a_part
                    .map_or_else(String::new, |number| format!("/parts/{number}")),
                asks,
            ),
        };
        let words: Vec<_> = [asks, self.given.place.in_a_query()]
            .into_iter()
            .flatten()
            .collect();
        let query = if words.is_empty() {
            String::new()
        } else {
            format!("?{}", words.join("&"))
        };
        format!("/works/{}{below_the_work}{query}", self.name.text())
    }

    fn method(&self) -> Result<Method, serde_json::Error> {
        let body = || {
            serde_json::to_string(&Body {
                state: self.act.state_that_it_asks_for().map(str::to_owned),
                done: self.act.mark_that_it_writes(),
                given: self.given.clone(),
            })
        };
        match (self.act, &self.given.branch) {
            (Act::Release, _) => Ok(Method::Delete),
            (Act::Note, Some(branch)) => serde_json::to_string(branch).map(Method::Post),
            (Act::Start | Act::Open | Act::Claim, _) => body().map(Method::Put),
            (Act::Request | Act::Tick | Act::Untick | Act::Note | Act::Complete, _) => {
                body().map(Method::Patch)
            }
        }
    }

    fn read(&self, answer: &WholeAnswer) -> Result<Answer, Failure> {
        let another_status = Failure::Request(requests::Failure::AnotherStatus(answer.status));
        match answer.status {
            StatusCode::NO_CONTENT if self.act == Act::Release => Ok(Answer::NotHeldByTheSession),
            StatusCode::OK if self.act != Act::Release => {
                let answered: AnswerWithAWork = answer.read().map_err(Failure::Request)?;
                let is_done = self.is_done_in(&answered.work);
                let person = self.person_named_with(answered.work.person);
                if is_done && person.is_some() == self.given.person.is_some() {
                    Ok(Answer::Done {
                        work: Box::new(answered.work.work),
                        person,
                    })
                } else {
                    Err(Failure::OfAnotherCommand)
                }
            }
            StatusCode::BAD_REQUEST | StatusCode::NOT_FOUND | StatusCode::CONFLICT => answer
                .read::<AnswerWithARefusal>()
                .ok()
                .and_then(|answer| answer.error.refusal())
                .map(Answer::Refused)
                .ok_or(another_status),
            _ => Err(another_status),
        }
    }

    fn send_in_one_request_to(&self, server: &mut Server) -> Result<Answer, Failure> {
        let request = Request {
            method: self.method().map_err(Failure::NotPutIntoJson)?,
            path: self.path(),
        };
        let answer = server
            .whole_answer_to(request, LONGEST_WAIT)
            .map_err(Failure::Request)?;
        self.read(&answer)
    }

    fn in_two(&self) -> Option<(FirstPart, [Self; 2])> {
        let Given {
            progress,
            waits,
            next,
            branch,
            ..
        } = &self.given;
        let has_a_text = [progress, waits, next].into_iter().any(Option::is_some);
        let with_the_texts = || Self {
            act: Act::Note,
            given: Given {
                branch: None,
                ..self.given.clone()
            },
            ..self.clone()
        };
        match self.act {
            Act::Note if has_a_text && branch.is_some() => {
                Some((FirstPart::TheBranch, [self.clone(), with_the_texts()]))
            }
            Act::Release if next.is_some() => {
                Some((FirstPart::WhatComesNext, [with_the_texts(), self.clone()]))
            }
            Act::Start
            | Act::Open
            | Act::Claim
            | Act::Request
            | Act::Tick
            | Act::Untick
            | Act::Note
            | Act::Release
            | Act::Complete => None,
        }
    }

    pub fn send_to(&self, server: &mut Server) -> Outcome {
        let Some((part, [first, rest])) = self.in_two() else {
            return Outcome {
                written_before: None,
                answer: self.send_in_one_request_to(server),
            };
        };
        let answer = first.send_in_one_request_to(server);
        if matches!(answer, Ok(Answer::Done { .. })) {
            Outcome {
                written_before: Some(part),
                answer: rest.send_in_one_request_to(server),
            }
        } else {
            Outcome {
                written_before: None,
                answer,
            }
        }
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
    let request = Request {
        method: Method::Patch(body),
        path: format!("/sessions/{}", later.text()),
    };
    works_in(&server.whole_answer_to(request, LONGEST_WAIT_OF_A_HOOK)?)
}

fn says_that_no_record_is_kept(answer: &WholeAnswer) -> bool {
    answer.status == StatusCode::NOT_FOUND
        && answer
            .read::<AnswerWithARefusal>()
            .is_ok_and(|answer| answer.error.code == "no-record")
}

pub fn works_told_to(
    session: Option<&Identifier>,
    server: &mut Server,
    longest: Duration,
) -> Result<Works, requests::Failure> {
    let query = session.map_or_else(String::new, |session| {
        format!("?session={}", session.text())
    });
    let request = Request {
        method: Method::Get,
        path: format!("/works{query}"),
    };
    let answer = server.whole_answer_to(request, longest)?;
    if says_that_no_record_is_kept(&answer) {
        Err(requests::Failure::NoRecordKept)
    } else {
        works_in(&answer)
    }
}
