use std::time::Duration;

use http::StatusCode;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::field::Field;
use crate::identifier::Identifier;
use crate::record_of_works::percent_encoded;
use crate::requests::{self, LONGEST_WAIT, Method, Request, Server, WholeAnswer};
use crate::sent_code::SentCode;

const MOST_BYTES_OF_A_CHECK: u64 = 2_100_000;
const CANCELED: &str = r#"{"state":"canceled"}"#;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatIsSent {
    pub command: Vec<String>,
    pub ends_after_seconds: u64,
    #[serde(flatten)]
    pub code: SentCode,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    NoComputer,
    NoDatabase,
    UnknownOrganization,
    AmbiguousOrganization(Vec<String>),
    TooLarge,
    ForAnotherReason(String),
    WithoutAWord(StatusCode),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reception {
    Taken,
    Refused(Refusal),
    Failed,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum State {
    Waiting,
    Running {
        computer: String,
    },
    Ended {
        #[serde(rename = "exitStatus", deserialize_with = "Option::deserialize")]
        exit_status: Option<u8>,
        output: String,
    },
    Returned {
        reason: String,
    },
    Canceled,
    Lost,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Told {
    State(State),
    NotThere,
    Nothing,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct AnswerWithACheck {
    check: State,
    #[serde(flatten)]
    _others: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Reason {
    code: String,
    #[serde(default)]
    organizations: Field<Vec<String>>,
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

pub struct SentCheck {
    server: Server,
    path: String,
}

impl Refusal {
    fn of(answer: &WholeAnswer) -> Self {
        let Ok(AnswerWithARefusal { error, .. }) = answer.read() else {
            return Self::WithoutAWord(answer.status);
        };
        match error.code.as_str() {
            "no-computer" => Self::NoComputer,
            "no-database" => Self::NoDatabase,
            "unknown-organization" => Self::UnknownOrganization,
            "ambiguous-organization" => {
                Self::AmbiguousOrganization(error.organizations.read().unwrap_or_default())
            }
            "too-large" => Self::TooLarge,
            code => Self::ForAnotherReason(code.to_owned()),
        }
    }
}

fn unless_it_failed(answer: Result<WholeAnswer, requests::Failure>) -> Option<WholeAnswer> {
    match answer {
        Ok(answer) if !answer.status.is_server_error() => Some(answer),
        Ok(_) | Err(_) => None,
    }
}

impl SentCheck {
    #[must_use]
    pub fn of(id: &Identifier, server: Server) -> Self {
        Self {
            server,
            path: format!("/checks/{}", id.text()),
        }
    }

    pub fn send(&mut self, organization: &str, body: &str) -> Reception {
        let request = Request {
            method: Method::Put(body.to_owned()),
            path: format!(
                "{}?organization={}",
                self.path,
                percent_encoded(organization)
            ),
        };
        match unless_it_failed(self.server.whole_answer_to(request, LONGEST_WAIT)) {
            Some(answer) if answer.status.is_success() => Reception::Taken,
            Some(answer) => Reception::Refused(Refusal::of(&answer)),
            None => Reception::Failed,
        }
    }

    pub fn state(&mut self) -> Told {
        let request = Request {
            method: Method::Get,
            path: self.path.clone(),
        };
        let answer = self
            .server
            .answer_of_at_most(MOST_BYTES_OF_A_CHECK, request);
        match unless_it_failed(answer) {
            Some(answer) if answer.status == StatusCode::NOT_FOUND => Told::NotThere,
            Some(answer) if answer.status == StatusCode::OK => answer
                .read()
                .map_or(Told::Nothing, |AnswerWithACheck { check, .. }| {
                    Told::State(check)
                }),
            Some(_) | None => Told::Nothing,
        }
    }

    pub fn is_canceled_within(&mut self, longest: Duration) -> bool {
        let request = Request {
            method: Method::Patch(CANCELED.to_owned()),
            path: self.path.clone(),
        };
        unless_it_failed(self.server.whole_answer_to(request, longest)).is_some()
    }
}
