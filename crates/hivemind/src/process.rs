use std::ffi::OsString;
use std::path::Path;

use hivemind_rules::is_the_process;
use serde::{Deserialize, Serialize};

#[cfg(target_os = "linux")]
use crate::process_on_linux::{arguments_of, parent_of, process_with};
#[cfg(target_os = "macos")]
use crate::process_on_macos::{arguments_of, parent_of, process_with};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Process {
    #[serde(rename = "process")]
    pub number: u32,
    pub began: u64,
    pub boot: Option<String>,
}

#[must_use]
pub fn variable_that_names_the_home(home: &Path) -> OsString {
    let mut variable = OsString::from("HOME=");
    variable.push(home);
    variable
}

impl Process {
    #[must_use]
    pub fn with_the_number(number: u32) -> Option<Self> {
        process_with(number)
    }

    #[must_use]
    pub fn arguments(&self) -> Option<Vec<OsString>> {
        arguments_of(self.number)
    }

    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        parent_of(self.number).and_then(Self::with_the_number)
    }

    #[must_use]
    pub fn is_there(&self) -> bool {
        let now = Self::with_the_number(self.number).filter(|now| now.boot == self.boot);
        is_the_process(
            now.is_some(),
            self.began,
            now.map_or(0, |process| process.began),
        )
    }
}
