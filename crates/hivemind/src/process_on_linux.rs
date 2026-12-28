use std::fs;
use std::path::Path;

use crate::process::Process;

const FOLDER_OF_THE_PROCESSES: &str = "/proc";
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
