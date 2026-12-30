use std::path::Path;

use crate::companion;
use crate::hook_in_the_settings::Programs;
use crate::hooks_of_a_session::HooksOfASession;
use crate::last_round::LastRound;
use crate::last_sign::LastSign;
use crate::own_folder::{self, OwnFolder};
use crate::settings::{self, SignsOfSessions};

const NOTHING: &str = "none";
const TURNED_OFF: &str = "off";
const HOW_THE_HOOK_COMES_TO_AN_END: &str = "The works of a session that its person leaves stay held. `hivemind hook add` puts the hook in that lets go of them.";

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

fn line_of_the_signs(own: &OwnFolder) -> String {
    if settings::of_this_computer(own)
        .is_ok_and(|settings| matches!(settings.signs, SignsOfSessions::AreOff))
    {
        return line_of(&["signs", TURNED_OFF]);
    }
    LastSign::kept_on_this_computer(own)
        .and_then(|sign| {
            let time = sign.time_in_utc()?;
            Some(line_of(&["signs", &time, sign.met()]))
        })
        .unwrap_or_else(|| line_of(&["signs", NOTHING]))
}

#[must_use]
pub fn lines_of_the_hook(programs: &Programs) -> String {
    let at_a_start = programs.at_a_start.as_deref();
    let of_the_leaving = match (programs.at_an_end.as_deref(), at_a_start) {
        (Some(program), _) => line_of(&["leaving", program]),
        (None, Some(_)) => line_of(&["leaving", NOTHING, HOW_THE_HOOK_COMES_TO_AN_END]),
        (None, None) => line_of(&["leaving", NOTHING]),
    };
    line_of(&["hook", at_a_start.unwrap_or(NOTHING)]) + &of_the_leaving
}

#[must_use]
pub fn line_of_the_questions(own: &OwnFolder, hivemind: &Path) -> String {
    let settings = match settings::of_this_computer(own) {
        Ok(settings) => settings,
        Err(cause) => return line_of(&["questions", "unknown", &cause.to_string()]),
    };
    match HooksOfASession::that_can_be_given_to(&settings.agent, hivemind) {
        Ok(_) if settings.answers => line_of(&["questions", "answered on the web"]),
        Ok(_) => line_of(&["questions", "told"]),
        Err(cause) => line_of(&["questions", "not told", &cause.to_string()]),
    }
}

pub fn lines_on_what_the_companions_do(own: &OwnFolder) -> Result<String, own_folder::Failure> {
    let companions = line_of(&[
        "companions",
        &companion::count_of_those_that_run(own)?.to_string(),
    ]);
    Ok(companions + &line_of_the_last_round(own) + &line_of_the_signs(own))
}
