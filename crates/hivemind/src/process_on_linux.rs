use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::closed_place::home_in;
use crate::process::{Process, variable_that_names_the_home};

const FOLDER_OF_THE_PROCESSES: &str = "/proc";
const END_OF_AN_ARGUMENT: u8 = 0;
const STATES_OF_AN_ENDED_PROCESS: [&str; 2] = ["Z", "X"];
const FIELDS_BETWEEN_THE_STATE_AND_THE_BEGINNING: usize = 18;

#[must_use]
pub fn process_in(processes: &Path, number: u32) -> Option<Process> {
    let bytes = fs::read(processes.join(number.to_string()).join("stat")).ok()?;
    let line = String::from_utf8_lossy(&bytes);
    let (_, after_the_name) = line.rsplit_once(')')?;
    let mut fields = after_the_name.split_ascii_whitespace();
    let state = fields.next()?;
    let began = fields
        .nth(FIELDS_BETWEEN_THE_STATE_AND_THE_BEGINNING)?
        .parse()
        .ok()?;
    let boot = fs::read_to_string(processes.join("sys/kernel/random/boot_id")).ok()?;
    (!STATES_OF_AN_ENDED_PROCESS.contains(&state)).then(|| Process {
        number,
        began,
        boot: Some(boot.trim().to_owned()),
    })
}

#[must_use]
pub fn process_with(number: u32) -> Option<Process> {
    process_in(Path::new(FOLDER_OF_THE_PROCESSES), number)
}

#[must_use]
pub fn arguments_in(processes: &Path, number: u32) -> Option<Vec<OsString>> {
    let bytes = fs::read(processes.join(number.to_string()).join("cmdline")).ok()?;
    let arguments = bytes.strip_suffix(&[END_OF_AN_ARGUMENT])?;
    Some(
        arguments
            .split(|byte| *byte == END_OF_AN_ARGUMENT)
            .map(|argument| OsStr::from_bytes(argument).to_owned())
            .collect(),
    )
}

#[must_use]
pub fn arguments_of(number: u32) -> Option<Vec<OsString>> {
    arguments_in(Path::new(FOLDER_OF_THE_PROCESSES), number)
}

fn holds_the_variable(variables: &[u8], variable: &OsStr) -> bool {
    variables
        .split(|byte| *byte == END_OF_AN_ARGUMENT)
        .any(|one| one == variable.as_bytes())
}

#[must_use]
pub fn processes_of_the_place(place: &Path) -> Vec<i32> {
    let Ok(processes) = fs::read_dir(FOLDER_OF_THE_PROCESSES) else {
        return Vec::new();
    };
    let variable = variable_that_names_the_home(&home_in(place));
    processes
        .filter_map(|process| {
            let process = process.ok()?;
            let number = process.file_name().to_str()?.parse().ok()?;
            let variables = fs::read(process.path().join("environ")).ok()?;
            holds_the_variable(&variables, &variable).then_some(number)
        })
        .collect()
}

#[must_use]
pub fn load_of_the_last_minute_in(processes: &Path) -> Option<f64> {
    let line = fs::read_to_string(processes.join("loadavg")).ok()?;
    line.split_ascii_whitespace().next()?.parse().ok()
}

#[must_use]
pub fn load_of_the_last_minute() -> Option<f64> {
    load_of_the_last_minute_in(Path::new(FOLDER_OF_THE_PROCESSES))
}
