use std::fmt::Display;
use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::agent::in_single_quotes;
use crate::moment::{millisecond_of, second_in_utc_of};
use crate::one_line::in_one_line;
use crate::printed_work::{entries_of, group_of_this_session, line_of_the_name, names_of};
use crate::record_of_works::{Place, Work, Works};
use crate::requests::End;
use crate::session_of_a_command::{Failure, Session, WorkOfTheSession};

pub const LONGEST_WAIT: Duration = Duration::from_secs(5);
const MOST_UNITS_OF_UTF_16: usize = 10_000;
const LENGTHS_OF_A_SHORTENED_TEXT: [usize; 3] = [300, 60, 20];

#[derive(Clone, Copy)]
enum Form {
    AsTheServerGivesThem,
    WithTextsOf(usize),
    NamesOfTheFirst(usize),
}

#[must_use]
pub fn session_that_is_told(
    session: Result<Session, Failure>,
    is_opened_by_a_person: bool,
) -> Option<Result<Session, Failure>> {
    let is_told = is_opened_by_a_person
        || match &session {
            Ok(session) => session.work.is_some(),
            Err(Failure::SessionOfTwoWorks(..)) => true,
            Err(Failure::NoSession | Failure::RecordsNotListed(_)) => false,
        };
    is_told.then_some(session)
}

#[must_use]
pub fn line_on(work: &WorkOfTheSession, hivemind: &Path) -> String {
    let id = work.id.text();
    let hivemind = in_single_quotes(hivemind);
    let shows_it = format!("`{} work show {id}`", hivemind.to_string_lossy());
    let ended_as = |word: &str| {
        format!(
            "hivemind started this session for the work {id}, which ended as {word}. Nothing more is told of it. {shows_it} prints what it asked.\n"
        )
    };
    match work.end {
        None => format!(
            "hivemind started this session for the work {id}. {shows_it} prints what it asks. In the place of `show`, `link` with the address of a pull request behind the identifier tells the server of that pull request, and `complete` or `fail` tells it how the work ended.\n"
        ),
        Some(End::Completed) => ended_as("completed"),
        Some(End::Failed) => ended_as("failed"),
    }
}

#[must_use]
pub fn line_without_the_works(cause: &impl Display) -> String {
    format!(
        "The works that this session holds were not read, so it is not known which they are, also not from an earlier text of this kind in this conversation. {} `hivemind work list` reads them again.",
        in_one_line(&cause.to_string())
    )
}

fn line_on_the_reading(read_at: SystemTime) -> String {
    let time = second_in_utc_of(millisecond_of(read_at))
        .map_or_else(String::new, |time| format!(" at {time}"));
    format!(
        "The record of works, as hivemind read it{time} for this session. It replaces what an earlier text of this kind in this conversation says.\n"
    )
}

fn lines_on_the_others(works: &Works, places_that_are_missing: &[Place]) -> String {
    let numbers = format!(
        "Held by other sessions: {}. Held by no session: {}. None of these is a work of this session, and `hivemind work list` prints them.",
        works.others.len(),
        works.free.len()
    );
    if places_that_are_missing.is_empty() {
        numbers
    } else {
        format!(
            "{numbers}\nThe server could not read each place. The works of these are missing here: {}. It is not known who holds them, this session among them.",
            names_of(places_that_are_missing)
        )
    }
}

fn first_characters_of(text: &str, most: usize) -> String {
    let text = in_one_line(text);
    let first: String = text.chars().take(most).collect();
    if first.len() < text.len() {
        first + "…"
    } else {
        first
    }
}

fn entries_in(form: Form, works: &[Work]) -> String {
    match form {
        Form::AsTheServerGivesThem => entries_of(works),
        Form::WithTextsOf(most) => {
            let shortened =
                |work: &Work| work.with_each_long_text(|text| first_characters_of(text, most));
            entries_of(&works.iter().map(shortened).collect::<Vec<_>>())
        }
        Form::NamesOfTheFirst(count) => works.iter().take(count).map(line_of_the_name).collect(),
    }
}

fn line_on_the_shortening(form: Form, count: usize) -> String {
    let left_out = match form {
        Form::AsTheServerGivesThem => return String::new(),
        Form::WithTextsOf(_) => 0,
        Form::NamesOfTheFirst(told) => count.saturating_sub(told),
    };
    let names = if left_out == 0 {
        String::new()
    } else {
        format!(" {left_out} more names are left out,")
    };
    format!(
        "The works are shortened here,{names} and `hivemind work list` prints them as the server gives them.\n"
    )
}

fn form_that_fits(works: &[Work], fits: impl Fn(Form) -> bool) -> Form {
    let with_each_name = [Form::AsTheServerGivesThem]
        .into_iter()
        .chain(LENGTHS_OF_A_SHORTENED_TEXT.map(Form::WithTextsOf))
        .chain([Form::NamesOfTheFirst(works.len())])
        .find(|form| fits(*form));
    with_each_name.unwrap_or_else(|| {
        let counts: Vec<_> = (1..works.len()).collect();
        let most = counts.partition_point(|count| fits(Form::NamesOfTheFirst(*count)));
        Form::NamesOfTheFirst(most.max(1))
    })
}

#[must_use]
pub fn with_the_works(line_on_the_work: &str, works: &Works, read_at: SystemTime) -> String {
    let missing = works.not_read.as_deref().unwrap_or_default();
    let before = format!("{line_on_the_work}{}", line_on_the_reading(read_at));
    let after = lines_on_the_others(works, missing);
    let text_in = |form| {
        let group = group_of_this_session(entries_in(form, &works.yours), missing);
        let shortening = line_on_the_shortening(form, works.yours.len());
        format!("{before}{group}{shortening}{after}")
    };
    let form = if works.yours.is_empty() {
        Form::AsTheServerGivesThem
    } else {
        form_that_fits(&works.yours, |form| {
            text_in(form).encode_utf16().count() <= MOST_UNITS_OF_UTF_16
        })
    };
    text_in(form)
}
