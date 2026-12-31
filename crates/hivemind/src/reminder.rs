use std::fmt::Display;
use std::ops::Range;
use std::path::Path;
use std::time::SystemTime;

use crate::agent::in_single_quotes;
use crate::identifier::Identifier;
use crate::moment::{millisecond_of, second_in_utc_of};
use crate::one_line::in_one_line;
use crate::printed_work::{
    Entry, Groups, OPENED_BY_THIS_SESSION, command_that_claims, group_of_this_session,
    group_when_it_has_lines, line_of_the_name, names_of,
};
use crate::record_of_works::{Place, Work, Works};
use crate::requests::End;
use crate::session_of_a_command::{Failure, Session, WorkOfTheSession};

const MOST_UNITS_OF_UTF_16: usize = 10_000;
const LENGTHS_OF_A_SHORTENED_TEXT: [usize; 3] = [300, 60, 20];
const BESIDE_THE_ONES_ABOVE: &str = ", beside the ones above";
const WAITS_FOR_THE_PERSON: &str = "For the person of this computer, and held by no session. Another session wrote the text of each, and no person said it in this session. A claim holds one:";

#[derive(Clone, Copy, Debug)]
pub enum PassedOn {
    No,
    NotKnown,
}

#[derive(Clone, Copy)]
enum FormOfWorks {
    AsTheServerGivesThem,
    WithTextsOf(usize),
    NamesOfTheFirst(usize),
}

#[derive(Clone, Copy)]
enum Told {
    ByItsName,
    WithItsClaim,
}

#[derive(Clone, Copy)]
struct Form {
    held: FormOfWorks,
    commands: usize,
    for_a_person: FormOfWorks,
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

fn number_beside_those_above(number: usize, of_all: usize) -> String {
    let beside = if number == of_all {
        ""
    } else {
        BESIDE_THE_ONES_ABOVE
    };
    format!("{beside}: {number}")
}

fn line_on_the_numbers(others: &str, free: &str) -> String {
    format!(
        "Held by other sessions{others}. Held by no session{free}. None of these is a work of this session, and `hivemind work list` prints them."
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

fn line_of_the_command(work: &Work) -> String {
    format!("  {}\n", command_that_claims(work))
}

impl Told {
    fn text_of(self, entry: &Entry) -> String {
        match self {
            Self::ByItsName => entry.text(),
            Self::WithItsClaim => format!(
                "{}    claim: {}\n",
                entry.text(),
                command_that_claims(&entry.work)
            ),
        }
    }

    fn line_alone(self, entry: &Entry) -> String {
        match self {
            Self::ByItsName => line_of_the_name(&entry.work),
            Self::WithItsClaim => line_of_the_command(&entry.work),
        }
    }

    fn entries_in(self, form: FormOfWorks, entries: &[Entry]) -> String {
        match form {
            FormOfWorks::AsTheServerGivesThem => {
                entries.iter().map(|entry| self.text_of(entry)).collect()
            }
            FormOfWorks::WithTextsOf(most) => entries
                .iter()
                .map(|entry| entry.with_each_long_text(|text| first_characters_of(text, most)))
                .map(|entry| self.text_of(&entry))
                .collect(),
            FormOfWorks::NamesOfTheFirst(count) => entries
                .iter()
                .take(count)
                .map(|entry| self.line_alone(entry))
                .collect(),
        }
    }

    fn lines_in(self, form: FormOfWorks, entries: &[Entry]) -> String {
        self.entries_in(form, entries) + &line_on_the_shortening(form, entries.len())
    }
}

fn line_on_the_shortening(form: FormOfWorks, count: usize) -> String {
    if count == 0 {
        return String::new();
    }
    let left_out = match form {
        FormOfWorks::AsTheServerGivesThem => return String::new(),
        FormOfWorks::WithTextsOf(_) => 0,
        FormOfWorks::NamesOfTheFirst(told) => count.saturating_sub(told),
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

fn lines_on_those_let_go_of(works: &[Work], told: usize) -> String {
    if works.is_empty() {
        return String::new();
    }
    let commands: String = works.iter().take(told).map(line_of_the_command).collect();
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

fn lines_on_works_for_a_person(form: FormOfWorks, groups: &Groups) -> String {
    let (of_the_waiting, of_the_opened) = match form {
        FormOfWorks::AsTheServerGivesThem | FormOfWorks::WithTextsOf(_) => (form, form),
        FormOfWorks::NamesOfTheFirst(count) => (
            form,
            FormOfWorks::NamesOfTheFirst(count.saturating_sub(groups.for_the_person.len())),
        ),
    };
    group_when_it_has_lines(
        WAITS_FOR_THE_PERSON,
        &Told::WithItsClaim.lines_in(of_the_waiting, &groups.for_the_person),
    ) + &group_when_it_has_lines(
        OPENED_BY_THIS_SESSION,
        &Told::ByItsName.lines_in(of_the_opened, &groups.opened),
    )
}

fn most_that_fit(counts: Range<usize>, fits: impl Fn(usize) -> bool) -> Option<usize> {
    let counts: Vec<_> = counts.collect();
    let fitting = counts.partition_point(|count| fits(*count));
    counts.into_iter().take(fitting).next_back()
}

fn forms_that_leave_no_name_out(count: usize) -> impl Iterator<Item = FormOfWorks> {
    [FormOfWorks::AsTheServerGivesThem]
        .into_iter()
        .chain(LENGTHS_OF_A_SHORTENED_TEXT.map(FormOfWorks::WithTextsOf))
        .chain([FormOfWorks::NamesOfTheFirst(count)])
}

fn form_for_a_person_that_fits(groups: &Groups, fits: impl Fn(FormOfWorks) -> bool) -> FormOfWorks {
    let waiting = groups.for_the_person.len();
    let count = waiting + groups.opened.len();
    let fits_with_names = |told| fits(FormOfWorks::NamesOfTheFirst(told));
    forms_that_leave_no_name_out(count)
        .find(|form| fits(*form))
        .unwrap_or_else(|| {
            FormOfWorks::NamesOfTheFirst(
                most_that_fit(waiting..count, fits_with_names)
                    .or_else(|| most_that_fit(0..waiting, fits_with_names))
                    .unwrap_or_default(),
            )
        })
}

fn form_that_fits(whole: Form, count_of_the_held: usize, fits: impl Fn(Form) -> bool) -> Form {
    let with_names = |told| Form {
        held: FormOfWorks::NamesOfTheFirst(told),
        ..whole
    };
    let without_commands = |told| Form {
        commands: 0,
        ..with_names(told)
    };
    let with_each_command = forms_that_leave_no_name_out(count_of_the_held)
        .map(|held| Form { held, ..whole })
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
pub fn with_the_works(line_on_the_work: &str, mut works: Works, read_at: SystemTime) -> String {
    let missing = works.not_read.take().unwrap_or_default();
    let count_of_others = works.others.len();
    let count_of_free_ones = works.free.len();
    let let_go_of: Vec<_> = works
        .free
        .extract_if(.., |free| free.was_let_go_of())
        .map(|free| free.listed.work)
        .collect();
    let groups = Groups::of(works);
    let before = format!("{line_on_the_work}{}", line_on_the_reading(read_at));
    let numbers = line_on_the_numbers(
        &number_beside_those_above(groups.of_others.len(), count_of_others),
        &number_beside_those_above(groups.free.len(), count_of_free_ones),
    );
    let after = numbers + &line_on_the_places_that_are_missing(&missing);
    let text_in = |form: Form| {
        let held = Told::ByItsName.lines_in(form.held, &groups.held);
        let group = group_of_this_session(held, &missing);
        let commands = lines_on_those_let_go_of(&let_go_of, form.commands);
        let for_a_person = lines_on_works_for_a_person(form.for_a_person, &groups);
        format!("{before}{group}{commands}{for_a_person}{after}")
    };
    let fits = |form: Form| text_in(form).encode_utf16().count() <= MOST_UNITS_OF_UTF_16;
    let with_each_text_that_is_held = Form {
        held: FormOfWorks::AsTheServerGivesThem,
        commands: let_go_of.len(),
        for_a_person: FormOfWorks::NamesOfTheFirst(0),
    };
    let form = form_that_fits(with_each_text_that_is_held, groups.held.len(), fits);
    let for_a_person = form_for_a_person_that_fits(&groups, |for_a_person| {
        fits(Form {
            for_a_person,
            ..form
        })
    });
    text_in(Form {
        for_a_person,
        ..form
    })
}
