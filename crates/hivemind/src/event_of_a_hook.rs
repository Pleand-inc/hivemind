use std::fmt;
use std::io::{self, Read};

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::calls_that_ran::CallThatRan;
use crate::identifier::Identifier;
use crate::json::Json;
use crate::requests::Asked;

const TOOLS_WHOSE_INPUT_IS_LEFT_OUT: [&str; 2] = ["AskUserQuestion", "ExitPlanMode"];
const NO_INPUT: &str = "{}";
const LONGEST_NAME_OF_A_TOOL: usize = 200;
const MOST_BYTES_OF_AN_INPUT: usize = 65_536;

#[derive(Debug)]
pub enum Failure {
    NotRead(io::Error),
    AnotherForm(serde_json::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(cause) => write!(
                formatter,
                "The event of Claude Code could not be read: {cause}"
            ),
            Self::AnotherForm(place) => write!(
                formatter,
                "The event of Claude Code is no JSON that hivemind can read: see line {}, column {}.",
                place.line(),
                place.column()
            ),
        }
    }
}

#[derive(Deserialize)]
#[serde(expecting = "an object")]
pub struct Event {
    prompt_id: Option<String>,
    tool_use_id: Option<String>,
    #[serde(default)]
    tool_name: String,
    tool_input: Option<Box<RawValue>>,
    #[serde(flatten)]
    _others: IgnoredAny,
}

impl Event {
    pub fn read_from(mut input: impl Read) -> Result<Self, Failure> {
        let mut text = Vec::new();
        input.read_to_end(&mut text).map_err(Failure::NotRead)?;
        serde_json::from_slice(&text).map_err(Failure::AnotherForm)
    }

    fn input(&self) -> &str {
        self.tool_input
            .as_ref()
            .map_or(NO_INPUT, |input| input.get())
    }

    fn leaves_its_input_out(&self) -> bool {
        TOOLS_WHOSE_INPUT_IS_LEFT_OUT.contains(&self.tool_name.as_str())
    }

    fn what_equal_ones_share(&self) -> Result<Vec<u8>, serde_json::Error> {
        let input = if self.leaves_its_input_out() {
            None
        } else {
            Some(Json::in_the_text(self.input().as_bytes())?.written_as_equal_ones_are()?)
        };
        serde_json::to_vec(&(&self.prompt_id, &self.tool_name, input))
    }

    pub fn digest(&self) -> Result<String, Failure> {
        let shared = self.what_equal_ones_share().map_err(Failure::AnotherForm)?;
        Ok(Sha256::digest(shared)
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 15])
            .filter_map(|half| char::from_digit(half.into(), 16))
            .collect())
    }

    pub fn call_that_ran_at(self, millisecond: u64) -> Result<CallThatRan, Failure> {
        Ok(CallThatRan {
            digest: self.digest()?,
            id: self
                .tool_use_id
                .unwrap_or_else(|| Identifier::made_at_random().text().to_owned()),
            at: millisecond,
        })
    }

    #[must_use]
    pub fn asked(self) -> Option<Asked> {
        let has_a_name = (1..=LONGEST_NAME_OF_A_TOOL).contains(&self.tool_name.chars().count());
        if !has_a_name || self.leaves_its_input_out() {
            return None;
        }
        let mut input = self.input().to_owned();
        let sent = input.floor_char_boundary(MOST_BYTES_OF_AN_INPUT);
        let cut = sent < input.len();
        input.truncate(sent);
        Some(Asked {
            tool: self.tool_name,
            input,
            cut,
        })
    }
}
