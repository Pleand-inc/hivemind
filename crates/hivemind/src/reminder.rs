use std::fmt::Display;
use std::ops::Range;
use std::path::Path;
use std::time::SystemTime;

use crate::agent::in_single_quotes;
use crate::identifier::Identifier;
use crate::moment::{millisecond_of, second_in_utc_of};
use crate::one_line::in_one_line;
use crate::printed_work::{
    command_that_claims, entries_of, group_of_this_session, line_of_the_name, names_of,
};
use crate::record_of_works::{Place, Work, Works};
use crate::requests::End;
use crate::session_of_a_command::{Failure, Session, WorkOfTheSession};

const MOST_UNITS_OF_UTF_16: usize = 10_000;
const LENGTHS_OF_A_SHORTENED_TEXT: [usize; 3] = [300, 60, 20];

#[derive(Clone, Copy, Debug)]
pub enum PassedOn {
    No,
    NotKnown,
}

#[derive(Clone, Copy)]
enum FormOfTheHeld {
    AsTheServerGivesThem,
    WithTextsOf(usize),
    NamesOfTheFirst(usize),
}

#[derive(Clone, Copy)]
struct Form {
    held: FormOfTheHeld,
    commands: usize,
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
pub fn line_without_a_note() -> String {
    "This session follows another one after `/clear`. hivemind has no note of that one, and its works were not passed on. A note is kept when `hivemind hook add` has put the hook at the end of a session too, and none is kept of a session that hivemind started for a work. When the person asks here for a work by its name, `hivemind work claim` with `--said` takes it over.\n".to_owned()
}

#[must_use]
pub fn names_in_a_sentence(earlier: &[&Identifier]) -> String {
    let names: Vec<_> = earlier
        .iter()
        .map(|session| session.text().chars().take(8).collect::<String>())
        .collect();
    match names.split_last() {
        Some((last, others)) if !others.is_empty() => format!("{} and {last}", others.join(", ")),
        Some(_) | None => names.concat(),
    }
}

#[must_use]
pub fn line_on_works_that_passed_on(earlier: &[&Identifier]) -> String {
    let names = names_in_a_sentence(earlier);
    let holders = if earlier.len() == 1 { &names } else { "they" };
    format!(
        "This session follows {names} after `/clear`, and holds the works that {holders} held.\n"
    )
}

#[must_use]
pub fn line_on_works_that_stayed(
    earlier: &[&Identifier],
    passed_on: PassedOn,
    cause: &str,
) -> String {
    let names = names_in_a_sentence(earlier);
    let (works, holder) = if earlier.len() == 1 {
        (format!("the works of {names}"), names.as_str())
    } else {
        ("the works that they held".to_owned(), "one of them")
    };
    let what_happened = match passed_on {
        PassedOn::No => format!("{works} were not passed on to it"),
        PassedOn::NotKnown => {
            format!("it is not known whether {works} were passed on to it")
        }
    };
    format!(
        "This session follows {names} after `/clear`, and {what_happened}. {cause} When the person asks here by its name for a work that `hivemind work list` gives to {holder}, `hivemind work claim` with `--said` takes it over.\n"
    )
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

fn line_on_the_numbers(others: usize, free: usize, beside: &str) -> String {
    format!(
        "Held by other sessions: {others}. Held by no session{beside}: {free}. None of these is a work of this session, and `hivemind work list` prints them."
    )
}

fn line_on_the_places_that_are_missing(places: &[Place]) -> String {
    if places.is_empty() {
        return String::new();
    }
    format!(
        "\nThe server could not read each place. The works of these are missing here: {}. It is not known who holds them, this session among them.",
        names_of(places)
    )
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

fn entries_in(form: FormOfTheHeld, works: &[Work]) -> String {
    match form {
        FormOfTheHeld::AsTheServerGivesThem => entries_of(works),
        FormOfTheHeld::WithTextsOf(most) => {
            let shortened =
                |work: &Work| work.with_each_long_text(|text| first_characters_of(text, most));
            entries_of(&works.iter().map(shortened).collect::<Vec<_>>())
        }
        FormOfTheHeld::NamesOfTheFirst(count) => {
            works.iter().take(count).map(line_of_the_name).collect()
        }
    }
}

fn line_on_the_shortening(form: FormOfTheHeld, count: usize) -> String {
    if count == 0 {
        return String::new();
    }
    let left_out = match form {
        FormOfTheHeld::AsTheServerGivesThem => return String::new(),
        FormOfTheHeld::WithTextsOf(_) => 0,
        FormOfTheHeld::NamesOfTheFirst(told) => count.saturating_sub(told),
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

fn lines_on_those_let_go_of(works: &[&Work], told: usize) -> String {
    if works.is_empty() {
        return String::new();
    }
    let commands: Vec<_> = works
        .iter()
        .take(told)
        .map(|work| format!("  {}\n", command_that_claims(work)))
        .collect();
    let commands = commands.concat();
    let left_out = match works.len().saturating_sub(told) {
        0 => String::new(),
        count => format!(
            "Left out of these: {count}. `hivemind work list` prints them among those that no session holds.\n"
        ),
    };
    format!(
        "Let go of when the person left this session, and held by no session now. A claim holds one again:\n{commands}{left_out}"
    )
}

fn most_that_fit(counts: Range<usize>, fits: impl Fn(usize) -> bool) -> Option<usize> {
    let counts: Vec<_> = counts.collect();
    let fitting = counts.partition_point(|count| fits(*count));
    counts.into_iter().take(fitting).next_back()
}

fn form_that_fits(whole: Form, count_of_the_held: usize, fits: impl Fn(Form) -> bool) -> Form {
    let with_names = |told| Form {
        held: FormOfTheHeld::NamesOfTheFirst(told),
        ..whole
    };
    let without_commands = |told| Form {
        commands: 0,
        ..with_names(told)
    };
    let with_each_command = [whole.held]
        .into_iter()
        .chain(LENGTHS_OF_A_SHORTENED_TEXT.map(FormOfTheHeld::WithTextsOf))
        .map(|held| Form { held, ..whole })
        .chain([with_names(count_of_the_held)])
        .find(|form| fits(*form));
    with_each_command
        .or_else(|| {
            let with_commands = |commands| Form {
                commands,
                ..with_names(count_of_the_held)
            };
            most_that_fit(0..whole.commands, |commands| fits(with_commands(commands)))
                .map(with_commands)
        })
        .unwrap_or_else(|| {
            let told = most_that_fit(1..count_of_the_held, |told| fits(without_commands(told)));
            without_commands(told.unwrap_or(1))
        })
}

#[must_use]
pub fn with_the_works(line_on_the_work: &str, works: &Works, read_at: SystemTime) -> String {
    let missing = works.not_read.as_deref().unwrap_or_default();
    let (let_go_of, free): (Vec<_>, Vec<_>) =
        works.free.iter().partition(|free| free.was_let_go_of());
    let let_go_of: Vec<_> = let_go_of.into_iter().map(|free| &free.work).collect();
    let before = format!("{line_on_the_work}{}", line_on_the_reading(read_at));
    let numbers = line_on_the_numbers(
        works.others.len(),
        free.len(),
        if let_go_of.is_empty() {
            ""
        } else {
            ", beside the ones above"
        },
    );
    let after = numbers + &line_on_the_places_that_are_missing(missing);
    let text_in = |form: Form| {
        let group = group_of_this_session(entries_in(form.held, &works.yours), missing);
        let shortening = line_on_the_shortening(form.held, works.yours.len());
        let commands = lines_on_those_let_go_of(&let_go_of, form.commands);
        format!("{before}{group}{shortening}{commands}{after}")
    };
    let whole = Form {
        held: FormOfTheHeld::AsTheServerGivesThem,
        commands: let_go_of.len(),
    };
    text_in(form_that_fits(whole, works.yours.len(), |form| {
        text_in(form).encode_utf16().count() <= MOST_UNITS_OF_UTF_16
    }))
}
