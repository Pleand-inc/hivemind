use std::io::{IsTerminal, Read};

use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::field::Field;

const END_OF_A_SESSION: &str = "SessionEnd";
const ENDED_AT_THE_PROMPT: &str = "prompt_input_exit";
const CLEAR: &str = "clear";
const ENDED_FROM_OUTSIDE: &str = "other";
const COMPACTION: &str = "compact";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    AfterAClear,
    AfterACompaction,
    Another,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhatHappened {
    Start(Start),
    ThePersonLeft,
    ThePersonClearedIt,
    ItWasEndedFromOutside,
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

fn start_from(source: Option<&str>) -> Start {
    match source {
        Some(CLEAR) => Start::AfterAClear,
        Some(COMPACTION) => Start::AfterACompaction,
        Some(_) | None => Start::Another,
    }
}

fn end_for(reason: Option<&str>) -> WhatHappened {
    match reason {
        Some(ENDED_AT_THE_PROMPT) => WhatHappened::ThePersonLeft,
        Some(CLEAR) => WhatHappened::ThePersonClearedIt,
        Some(ENDED_FROM_OUTSIDE) => WhatHappened::ItWasEndedFromOutside,
        Some(_) | None => WhatHappened::AnotherEnd,
    }
}

impl WhatHappened {
    const START: Self = Self::Start(Start::Another);

    fn told_by(input: Input) -> Self {
        if input.hook_event_name.read().as_deref() == Some(END_OF_A_SESSION) {
            end_for(input.reason.read().as_deref())
        } else {
            Self::Start(start_from(input.source.read().as_deref()))
        }
    }

    pub fn read_from(input: impl Read + IsTerminal) -> Self {
        if input.is_terminal() {
            return Self::START;
        }
        serde_json::from_reader(input).map_or(Self::START, Self::told_by)
    }
}
