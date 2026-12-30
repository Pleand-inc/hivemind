use std::io::{IsTerminal, Read};

use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::field::Field;

const END_OF_A_SESSION: &str = "SessionEnd";
const ENDED_AT_THE_PROMPT: &str = "prompt_input_exit";
const COMPACTION: &str = "compact";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhatHappened {
    Start { is_after_a_compaction: bool },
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
    #[serde(default)]
    source: Field<String>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

impl WhatHappened {
    const START: Self = Self::Start {
        is_after_a_compaction: false,
    };

    fn told_by(input: Input) -> Self {
        if input.hook_event_name.read().as_deref() != Some(END_OF_A_SESSION) {
            Self::Start {
                is_after_a_compaction: input.source.read().as_deref() == Some(COMPACTION),
            }
        } else if input.reason.read().as_deref() == Some(ENDED_AT_THE_PROMPT) {
            Self::ThePersonLeft
        } else {
            Self::AnotherEnd
        }
    }

    pub fn read_from(input: impl Read + IsTerminal) -> Self {
        if input.is_terminal() {
            return Self::START;
        }
        serde_json::from_reader(input).map_or(Self::START, Self::told_by)
    }
}
