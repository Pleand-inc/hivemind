use std::io::{IsTerminal, Read};

use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::field::Field;

const END_OF_A_SESSION: &str = "SessionEnd";
const ENDED_AT_THE_PROMPT: &str = "prompt_input_exit";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhatHappened {
    Start,
    ThePersonLeft,
    AnotherEnd,
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
struct Input {
    #[serde(default)]
    hook_event_name: Field<String>,
    #[serde(default)]
    reason: Field<String>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

impl WhatHappened {
    fn told_by(input: Input) -> Self {
        if input.hook_event_name.read().as_deref() != Some(END_OF_A_SESSION) {
            Self::Start
        } else if input.reason.read().as_deref() == Some(ENDED_AT_THE_PROMPT) {
            Self::ThePersonLeft
        } else {
            Self::AnotherEnd
        }
    }

    pub fn read_from(input: impl Read + IsTerminal) -> Self {
        if input.is_terminal() {
            return Self::Start;
        }
        serde_json::from_reader(input).map_or(Self::Start, Self::told_by)
    }
}
