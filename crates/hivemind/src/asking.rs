use crate::companion;
use crate::last_round::LastRound;
use crate::own_folder::{self, OwnFolder};

const NOTHING: &str = "none";

fn line_of(parts: &[&str]) -> String {
    let parts: Vec<_> = parts
        .iter()
        .map(|part| part.replace(char::is_control, " "))
        .collect();
    format!("{}\n", parts.join("\t"))
}

fn line_of_the_last_round(own: &OwnFolder) -> String {
    LastRound::kept_on_this_computer(own)
        .and_then(|round| {
            let time = round.time_in_utc()?;
            Some(line_of(&["round", &time, round.met()]))
        })
        .unwrap_or_else(|| line_of(&["round", NOTHING]))
}

#[must_use]
pub fn line_of_the_hook(program: Option<&str>) -> String {
    line_of(&["hook", program.unwrap_or(NOTHING)])
}

pub fn lines_of_the_companions_and_the_last_round(
    own: &OwnFolder,
) -> Result<String, own_folder::Failure> {
    let companions = line_of(&[
        "companions",
        &companion::count_of_those_that_run(own)?.to_string(),
    ]);
    Ok(companions + &line_of_the_last_round(own))
}
